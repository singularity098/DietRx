//! DietRx's engine. The Android app (Jetpack Compose) drives it through the
//! [Engine] object, which UniFFI exposes to Kotlin.
//!
//! * `kb`: the food knowledge base (`data/foods.txt`) and word matching
//! * `triggers`: what foods are made of, as far as the conditions care
//! * `conditions`: each condition's rules
//! * `analyze`: meal text → foods → scores and reasons
//! * `label`: ingredient lists, nutrition panels, Open Food Facts
//! * `menu`: restaurant menus, read from photos, every dish scored
//! * `symptoms`: symptoms, suspects and patterns
//! * `meds`: medications and supplements, their gut effects and food interactions
//! * `readings`: blood pressure, ECGs and bowel movements
//! * `motility`: what speeds the gut up or slows it down
//!
//! Everything is kept in one JSON file, `data.json`, written at once on
//! every change (to a temporary file, then renamed).

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

pub mod analyze;
pub mod conditions;
pub mod kb;
pub mod label;
pub mod meds;
pub mod menu;
pub mod model;
pub mod motility;
pub mod readings;
pub mod symptoms;
pub mod triggers;

pub use label::ParsedLabel;
pub use menu::{Coverage, MenuAnalysis, MenuItem, OcrLine};
pub use model::*;
pub use motility::{MotilityEffect, MotilityKnown, MotilityReport};
pub use readings::{ReadingView, VitalsSummary};
pub use symptoms::{Pattern, PatternKind, Suspect};

uniffi::setup_scaffolding!();

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum DietError {
    #[error("{msg}")]
    Io { msg: String },
    #[error("{msg}")]
    BadData { msg: String },
    #[error("{msg}")]
    NotFound { msg: String },
}

impl From<std::io::Error> for DietError {
    fn from(e: std::io::Error) -> Self {
        DietError::Io { msg: e.to_string() }
    }
}

impl From<serde_json::Error> for DietError {
    fn from(e: serde_json::Error) -> Self {
        DietError::BadData { msg: e.to_string() }
    }
}

type Result<T> = std::result::Result<T, DietError>;

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

static ID_COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn new_id() -> String {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0);
    let n = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{:x}-{:x}{:x}", now_ms(), nanos & 0xffff, n & 0xfff)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

// ------------------------------------------------------------------ records

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ConditionInfo {
    pub id: String,
    pub name: String,
    pub group: String,
    pub about: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SymptomInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ScoreChip {
    pub id: String,
    pub name: String,
    pub score: u8,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MealSummary {
    pub id: String,
    pub eaten_at_ms: i64,
    pub kind: MealKind,
    pub name: String,
    pub text: String,
    pub from_label: bool,
    pub overall: u8,
    /// The conditions scoring 4 or more, worst first.
    pub flagged: Vec<ScoreChip>,
    pub totals: Totals,
    /// Whether the score covers all of the meal (see `MealAnalysis::coverage`).
    pub coverage: Coverage,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct DayTotals {
    pub totals: Totals,
    pub meals: u32,
    pub worst: u8,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct RecentMeal {
    pub name: String,
    pub text: String,
    pub label: Option<LabelInput>,
    pub kind: MealKind,
    pub times: u32,
    pub overall: u8,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ImportResult {
    pub meals: u32,
    pub symptoms: u32,
    pub products: u32,
    pub meds: u32,
    pub readings: u32,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Counts {
    pub meals: u32,
    pub symptoms: u32,
    pub products: u32,
    pub meds: u32,
    pub readings: u32,
}

/// A medication or supplement on the list to pick from.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MedInfo {
    pub name: String,
    /// Brand and other names it goes by.
    pub aliases: Vec<String>,
    pub group: String,
    /// "SSRI antidepressant".
    pub class_label: String,
    pub supplement: bool,
    /// + speeds the gut, − slows it.
    pub motility: f64,
}

/// What's known about a medication or supplement (by the name it was logged as).
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MedDetail {
    pub name: String,
    /// It's on DietRx's list (anything else is kept as typed, with nothing known).
    pub known: bool,
    /// The list's name for it, when it was logged under another.
    pub listed_as: String,
    pub class_label: String,
    pub group: String,
    pub supplement: bool,
    pub motility: f64,
    /// "Slows the gut down", or empty.
    pub motility_word: String,
    pub motility_why: String,
    pub about: String,
    /// Foods and drinks that matter with it.
    pub foods: Vec<String>,
    /// Symptoms it commonly brings on.
    pub side_effects: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct GuideFood {
    pub name: String,
    pub score: u8,
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct HiddenName {
    pub name: String,
    /// Other names it goes by on labels.
    pub also: Vec<String>,
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ConditionGuide {
    pub id: String,
    pub name: String,
    pub about: String,
    /// Typical servings scoring 7–10.
    pub avoid: Vec<GuideFood>,
    /// 4–6.
    pub caution: Vec<GuideFood>,
    /// Foods that score 1 and actively help.
    pub helpful: Vec<GuideFood>,
    /// Label names that hide something this condition cares about.
    pub hidden: Vec<HiddenName>,
}

/// An export: the database, marked as DietRx's.
#[derive(Debug, Serialize, Deserialize)]
struct ExportFile {
    app: String,
    exported_at_ms: i64,
    #[serde(flatten)]
    db: Database,
}

// ------------------------------------------------------------------ engine

struct Inner {
    dir: PathBuf,
    db: Database,
}

impl Inner {
    fn path(&self) -> PathBuf {
        self.dir.join("data.json")
    }
}

/// By time, the order everything is kept in.
fn sort_logs(db: &mut Database) {
    db.meals.sort_by_key(|m| m.eaten_at_ms);
    db.symptoms.sort_by_key(|s| s.at_ms);
    db.meds.sort_by_key(|m| m.at_ms);
    db.readings.sort_by_key(|r| r.at_ms);
}

#[derive(uniffi::Object)]
pub struct Engine {
    inner: Mutex<Inner>,
}

/// The medications taken around a time: the routine ones, and any logged in
/// the 12 hours before (or 2 after).
fn taken_meds(db: &Database, at_ms: i64) -> Vec<(String, &'static meds::Class)> {
    let h = 3_600_000;
    let mut out: Vec<(String, &'static meds::Class)> = Vec::new();
    let logged = db.meds.iter().filter(|m| m.at_ms >= at_ms - 12 * h && m.at_ms <= at_ms + 2 * h).map(|m| m.name.as_str());
    for name in db.settings.my_meds.iter().map(|m| m.name.as_str()).chain(logged) {
        if let Some(d) = meds::lookup(name) {
            if !out.iter().any(|(n, _)| n.eq_ignore_ascii_case(name.trim())) {
                out.push((name.trim().to_string(), d.class()));
            }
        }
    }
    out
}

fn analysis_with(meal: &Meal, chosen: &[ChosenCondition], taken: &[(String, &'static meds::Class)]) -> MealAnalysis {
    let taken: Vec<analyze::TakenMed> = taken.iter().map(|(n, c)| (n.as_str(), *c)).collect();
    let mut a = match &meal.label {
        Some(l) => label::analyze_label_with(l, chosen, &taken),
        None => analyze::analyze_text_with(&meal.text, chosen, &taken),
    };
    if !meal.name.trim().is_empty() {
        a.title = meal.name.trim().to_string();
    }
    a
}

/// Every dose, under one spelling of its name ("metformin" and "Metformin" are the same).
fn med_doses(db: &Database) -> Vec<symptoms::MedDose> {
    let mut spelling: HashMap<String, String> = HashMap::new();
    db.meds
        .iter()
        .map(|m| {
            let name = m.name.trim();
            let name = spelling.entry(name.to_lowercase()).or_insert_with(|| name.to_string()).clone();
            symptoms::MedDose { id: m.id.clone(), name, at_ms: m.at_ms, drug: meds::lookup(&m.name) }
        })
        .collect()
}

/// Symptoms, with readings counted as the events they stand for.
fn symptom_events(db: &Database) -> Vec<SymptomLog> {
    let mut v: Vec<SymptomLog> = db.symptoms.clone();
    v.extend(db.readings.iter().flat_map(readings::events));
    v.sort_by_key(|s| s.at_ms);
    v
}

fn analysis_of(meal: &Meal, chosen: &[ChosenCondition]) -> MealAnalysis {
    let mut a = match &meal.label {
        Some(l) => label::analyze_label(l, chosen),
        None => analyze::analyze_text(&meal.text, chosen),
    };
    if !meal.name.trim().is_empty() {
        a.title = meal.name.trim().to_string();
    }
    a
}

fn summary_of(meal: &Meal, chosen: &[ChosenCondition]) -> MealSummary {
    let a = analysis_of(meal, chosen);
    MealSummary {
        id: meal.id.clone(),
        eaten_at_ms: meal.eaten_at_ms,
        kind: meal.kind,
        name: if a.title.is_empty() { meal.text.clone() } else { a.title.clone() },
        text: meal.text.clone(),
        from_label: meal.label.is_some(),
        overall: a.overall,
        flagged: a.scores.iter().filter(|s| s.score >= 4).map(|s| ScoreChip { id: s.id.clone(), name: s.name.clone(), score: s.score }).collect(),
        totals: a.totals,
        coverage: a.coverage,
    }
}

fn meal_comps(meals: &[Meal]) -> Vec<symptoms::MealComp<'_>> {
    let kb = kb::kb();
    meals
        .iter()
        .map(|m| {
            let (mut items, leftovers, panel) = match &m.label {
                Some(l) => (label::label_items(l).0, false, label::scaled_panel(l)),
                None => {
                    let (items, _, lo) = analyze::parse_meal(&m.text);
                    (items, lo, None)
                }
            };
            let (total, comps) = analyze::meal_comp(&mut items, panel.as_ref(), leftovers);
            let parts = items
                .iter()
                .zip(comps)
                .filter_map(|(it, c)| it.food.map(|f| (kb.food(f).name.clone(), c)))
                .collect();
            let product = m.label.as_ref().map(|l| l.product_name.as_str()).unwrap_or("");
            let name = [m.name.as_str(), product, m.text.as_str(), "A meal"].into_iter().find(|n| !n.trim().is_empty()).unwrap_or_default().to_string();
            symptoms::MealComp { meal: m, name, total, parts }
        })
        .collect()
}

impl Engine {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Makes a change and saves it. When it can't be saved, nothing has
    /// changed (so trying again doesn't log the same thing twice).
    fn change<R>(&self, f: impl FnOnce(&mut Database) -> Result<R>) -> Result<R> {
        let mut g = self.lock();
        let mut db = g.db.clone();
        let out = f(&mut db)?;
        sort_logs(&mut db);
        write_atomic(&g.path(), &serde_json::to_vec(&db)?)?;
        g.db = db;
        Ok(out)
    }
}

#[uniffi::export]
impl Engine {
    /// Opens (or starts) the data in `dir`. A data file that can't be
    /// understood is set aside, under another name, and reported as
    /// `BadData`: opening again then starts afresh.
    #[uniffi::constructor]
    pub fn new(dir: String) -> Result<Arc<Self>> {
        let dir = PathBuf::from(dir);
        fs::create_dir_all(&dir)?;
        let path = dir.join("data.json");
        let db = match fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice::<Database>(&bytes) {
                Ok(db) => db,
                Err(e) => {
                    // Keep the unreadable file rather than overwrite it.
                    fs::rename(&path, dir.join(format!("data-unreadable-{}.json", now_ms())))?;
                    return Err(DietError::BadData { msg: format!("The saved data couldn't be read: {e}") });
                }
            },
            // Only when there's no file yet: anything else, and the next
            // change would write over data that is still there.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Database::default(),
            Err(e) => return Err(e.into()),
        };
        // Warm the knowledge base up now rather than on the first keystroke.
        let _ = kb::kb();
        Ok(Arc::new(Engine { inner: Mutex::new(Inner { dir, db }) }))
    }

    pub fn settings(&self) -> Settings {
        self.lock().db.settings.clone()
    }

    pub fn set_settings(&self, settings: Settings) -> Result<()> {
        self.change(|db| {
            db.settings = settings;
            Ok(())
        })
    }

    // -------------------------------------------------------- analysis

    pub fn analyze_text(&self, text: String) -> MealAnalysis {
        let (chosen, taken) = {
            let g = self.lock();
            (g.db.settings.conditions.clone(), taken_meds(&g.db, now_ms()))
        };
        let taken: Vec<analyze::TakenMed> = taken.iter().map(|(n, c)| (n.as_str(), *c)).collect();
        analyze::analyze_text_with(&text, &chosen, &taken)
    }

    pub fn analyze_label(&self, label: LabelInput) -> MealAnalysis {
        let (chosen, taken) = {
            let g = self.lock();
            (g.db.settings.conditions.clone(), taken_meds(&g.db, now_ms()))
        };
        let taken: Vec<analyze::TakenMed> = taken.iter().map(|(n, c)| (n.as_str(), *c)).collect();
        label::analyze_label_with(&label, &chosen, &taken)
    }

    /// A restaurant menu's pages (their text, one per photo): every dish on
    /// it, least concern first.
    pub fn analyze_menu(&self, pages: Vec<String>) -> MenuAnalysis {
        let chosen = self.lock().db.settings.conditions.clone();
        menu::analyze_menu(&pages, &chosen)
    }

    // -------------------------------------------------------- meals

    pub fn log_meal(&self, input: MealInput) -> Result<String> {
        self.change(|db| {
            let id = new_id();
            db.meals.push(Meal {
                id: id.clone(),
                eaten_at_ms: input.eaten_at_ms,
                kind: input.kind,
                name: input.name,
                text: input.text,
                label: input.label,
                notes: input.notes,
            });
            Ok(id)
        })
    }

    pub fn update_meal(&self, id: String, input: MealInput) -> Result<()> {
        self.change(|db| {
            let m = db.meals.iter_mut().find(|m| m.id == id).ok_or(DietError::NotFound { msg: "That meal is gone".into() })?;
            m.eaten_at_ms = input.eaten_at_ms;
            m.kind = input.kind;
            m.name = input.name;
            m.text = input.text;
            m.label = input.label;
            m.notes = input.notes;
            Ok(())
        })
    }

    pub fn delete_meal(&self, id: String) -> Result<()> {
        self.change(|db| {
            db.meals.retain(|m| m.id != id);
            Ok(())
        })
    }

    pub fn meal(&self, id: String) -> Option<Meal> {
        self.lock().db.meals.iter().find(|m| m.id == id).cloned()
    }

    pub fn analyze_meal(&self, id: String) -> Option<MealAnalysis> {
        let g = self.lock();
        let m = g.db.meals.iter().find(|m| m.id == id)?;
        Some(analysis_with(m, &g.db.settings.conditions, &taken_meds(&g.db, m.eaten_at_ms)))
    }

    /// Meals eaten in [from, to), oldest first.
    pub fn meals_between(&self, from_ms: i64, to_ms: i64) -> Vec<MealSummary> {
        let g = self.lock();
        let chosen = &g.db.settings.conditions;
        g.db.meals.iter().filter(|m| m.eaten_at_ms >= from_ms && m.eaten_at_ms < to_ms).map(|m| summary_of(m, chosen)).collect()
    }

    pub fn day_totals(&self, from_ms: i64, to_ms: i64) -> DayTotals {
        let list = self.meals_between(from_ms, to_ms);
        let mut t = Totals::default();
        for m in &list {
            let s = &m.totals;
            t.kcal += s.kcal;
            t.carbs_g += s.carbs_g;
            t.sugar_g += s.sugar_g;
            t.added_sugar_g += s.added_sugar_g;
            t.sucrose_g += s.sucrose_g;
            t.fiber_g += s.fiber_g;
            t.fat_g += s.fat_g;
            t.protein_g += s.protein_g;
            t.sodium_mg += s.sodium_mg;
            t.potassium_mg += s.potassium_mg;
            t.caffeine_mg += s.caffeine_mg;
            t.alcohol_g += s.alcohol_g;
            t.glycemic_load += s.glycemic_load;
            t.net_carbs_g += s.net_carbs_g;
        }
        DayTotals { totals: t, meals: list.len() as u32, worst: list.iter().map(|m| m.overall).max().unwrap_or(0) }
    }

    /// A warning when caffeine dropped sharply yesterday compared with the
    /// week before, or is over the safe daily amount today.
    pub fn caffeine_note(&self, day_start_ms: i64) -> Option<String> {
        let day = 86_400_000i64;
        let (yesterday_start, tomorrow) = (day_start_ms - day, day_start_ms + day);
        let meals: Vec<(i64, f64)> = self.meals_between(day_start_ms - 8 * day, tomorrow).iter().map(|m| (m.eaten_at_ms, m.totals.caffeine_mg)).collect();
        let caffeine = |from: i64, to: i64| -> f64 { meals.iter().filter(|m| m.0 >= from && m.0 < to).map(|m| m.1).sum() };
        // A day nothing at all was logged says nothing about its coffee.
        let logged_yesterday = {
            let g = self.lock();
            let yesterday = |at: i64| at >= yesterday_start && at < day_start_ms;
            g.db.meals.iter().any(|m| yesterday(m.eaten_at_ms))
                || g.db.symptoms.iter().any(|s| yesterday(s.at_ms))
                || g.db.meds.iter().any(|m| yesterday(m.at_ms))
                || g.db.readings.iter().any(|r| yesterday(r.at_ms))
        };
        let usual = symptoms::usual_caffeine(&meals, yesterday_start);
        let yesterday = caffeine(yesterday_start, day_start_ms);
        if logged_yesterday && usual >= 100.0 && yesterday < usual * 0.5 {
            return Some(format!(
                "Your caffeine fell to {:.0} mg yesterday from about {:.0} mg a day the week before. Cutting back by more than about a quarter a week can bring withdrawal headaches, fatigue and, in some people, palpitations: taper gradually.",
                yesterday, usual
            ));
        }
        let today = caffeine(day_start_ms, tomorrow);
        (today > 400.0).then(|| format!("{today:.0} mg of caffeine today: over the 400 mg a day most adults can safely have."))
    }

    /// Meals logged before, most often first (for logging them again).
    pub fn recent_meals(&self, limit: u32) -> Vec<RecentMeal> {
        let g = self.lock();
        let chosen = &g.db.settings.conditions;
        let mut out: Vec<(RecentMeal, i64)> = Vec::new();
        for m in g.db.meals.iter().rev() {
            let key = |r: &RecentMeal| r.text == m.text && r.label.as_ref().map(|l| &l.barcode) == m.label.as_ref().map(|l| &l.barcode) && r.label.as_ref().map(|l| &l.product_name) == m.label.as_ref().map(|l| &l.product_name);
            if let Some(r) = out.iter_mut().find(|(r, _)| key(r)) {
                r.0.times += 1;
                continue;
            }
            if out.len() >= 60 {
                continue;
            }
            let a = analysis_of(m, chosen);
            out.push((
                RecentMeal { name: if a.title.is_empty() { m.text.clone() } else { a.title.clone() }, text: m.text.clone(), label: m.label.clone(), kind: m.kind, times: 1, overall: a.overall },
                m.eaten_at_ms,
            ));
        }
        out.sort_by(|a, b| b.0.times.cmp(&a.0.times).then(b.1.cmp(&a.1)));
        out.into_iter().take(limit as usize).map(|r| r.0).collect()
    }

    // -------------------------------------------------------- symptoms

    pub fn log_symptom(&self, input: SymptomInput) -> Result<String> {
        self.change(|db| {
            let id = new_id();
            db.symptoms.push(SymptomLog { id: id.clone(), at_ms: input.at_ms, symptom: input.symptom, severity: input.severity.min(10), notes: input.notes });
            Ok(id)
        })
    }

    pub fn update_symptom(&self, id: String, input: SymptomInput) -> Result<()> {
        self.change(|db| {
            let s = db.symptoms.iter_mut().find(|s| s.id == id).ok_or(DietError::NotFound { msg: "That entry is gone".into() })?;
            s.at_ms = input.at_ms;
            s.symptom = input.symptom;
            s.severity = input.severity.min(10);
            s.notes = input.notes;
            Ok(())
        })
    }

    pub fn delete_symptom(&self, id: String) -> Result<()> {
        self.change(|db| {
            db.symptoms.retain(|s| s.id != id);
            Ok(())
        })
    }

    pub fn symptom(&self, id: String) -> Option<SymptomLog> {
        self.lock().db.symptoms.iter().find(|s| s.id == id).cloned()
    }

    pub fn symptoms_between(&self, from_ms: i64, to_ms: i64) -> Vec<SymptomLog> {
        self.lock().db.symptoms.iter().filter(|s| s.at_ms >= from_ms && s.at_ms < to_ms).cloned().collect()
    }

    /// The meals most likely to have set off a logged symptom.
    pub fn suspects(&self, symptom_id: String) -> Vec<Suspect> {
        let g = self.lock();
        let Some(log) = g.db.symptoms.iter().find(|s| s.id == symptom_id) else { return Vec::new() };
        let from = log.at_ms - 8 * 86_400_000;
        let meals: Vec<Meal> = g.db.meals.iter().filter(|m| m.eaten_at_ms >= from && m.eaten_at_ms <= log.at_ms).cloned().collect();
        let comps = meal_comps(&meals);
        symptoms::suspects(log, &comps, &g.db.settings.conditions, &med_doses(&g.db))
    }

    /// Triggers, foods and medications that keep coming before a symptom
    /// (or an out-of-the-ordinary reading).
    pub fn patterns(&self) -> Vec<Pattern> {
        let g = self.lock();
        let comps = meal_comps(&g.db.meals);
        symptoms::patterns(&symptom_events(&g.db), &comps, &med_doses(&g.db))
    }

    // -------------------------------------------------------- medications

    pub fn log_meds(&self, inputs: Vec<MedInput>) -> Result<()> {
        self.change(|db| {
            for input in inputs.into_iter().filter(|i| !i.name.trim().is_empty()) {
                db.meds.push(MedLog { id: new_id(), at_ms: input.at_ms, name: input.name.trim().to_string(), dose: input.dose.trim().to_string(), notes: input.notes });
            }
            Ok(())
        })
    }

    pub fn update_med(&self, id: String, input: MedInput) -> Result<()> {
        self.change(|db| {
            let m = db.meds.iter_mut().find(|m| m.id == id).ok_or(DietError::NotFound { msg: "That entry is gone".into() })?;
            m.at_ms = input.at_ms;
            m.name = input.name.trim().to_string();
            m.dose = input.dose.trim().to_string();
            m.notes = input.notes;
            Ok(())
        })
    }

    pub fn delete_med(&self, id: String) -> Result<()> {
        self.change(|db| {
            db.meds.retain(|m| m.id != id);
            Ok(())
        })
    }

    pub fn med(&self, id: String) -> Option<MedLog> {
        self.lock().db.meds.iter().find(|m| m.id == id).cloned()
    }

    pub fn meds_between(&self, from_ms: i64, to_ms: i64) -> Vec<MedLog> {
        self.lock().db.meds.iter().filter(|m| m.at_ms >= from_ms && m.at_ms < to_ms).cloned().collect()
    }

    /// Names logged before, most often first (for picking again).
    pub fn recent_med_names(&self, limit: u32) -> Vec<String> {
        let g = self.lock();
        let mut counts: Vec<(String, u32, i64)> = Vec::new();
        for m in &g.db.meds {
            match counts.iter_mut().find(|c| c.0.eq_ignore_ascii_case(&m.name)) {
                Some(c) => {
                    c.1 += 1;
                    c.2 = c.2.max(m.at_ms);
                }
                None => counts.push((m.name.clone(), 1, m.at_ms)),
            }
        }
        counts.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.cmp(&a.2)));
        counts.into_iter().take(limit as usize).map(|c| c.0).collect()
    }

    // -------------------------------------------------------- readings

    pub fn log_reading(&self, input: ReadingInput) -> Result<String> {
        self.change(|db| {
            let id = new_id();
            db.readings.push(reading_from(id.clone(), input));
            Ok(id)
        })
    }

    pub fn update_reading(&self, id: String, input: ReadingInput) -> Result<()> {
        self.change(|db| {
            let r = db.readings.iter_mut().find(|r| r.id == id).ok_or(DietError::NotFound { msg: "That reading is gone".into() })?;
            *r = reading_from(id, input);
            Ok(())
        })
    }

    pub fn delete_reading(&self, id: String) -> Result<()> {
        self.change(|db| {
            db.readings.retain(|r| r.id != id);
            Ok(())
        })
    }

    pub fn reading(&self, id: String) -> Option<ReadingView> {
        let g = self.lock();
        let r = g.db.readings.iter().find(|r| r.id == id)?;
        Some(readings::view(r, &g.db.readings))
    }

    /// Readings taken in [from, to), oldest first, with what each means.
    pub fn readings_between(&self, from_ms: i64, to_ms: i64) -> Vec<ReadingView> {
        let g = self.lock();
        g.db.readings.iter().filter(|r| r.at_ms >= from_ms && r.at_ms < to_ms).map(|r| readings::view(r, &g.db.readings)).collect()
    }

    /// The meals and medications most likely behind an out-of-the-ordinary reading.
    pub fn reading_suspects(&self, reading_id: String) -> Vec<Suspect> {
        let g = self.lock();
        let Some(r) = g.db.readings.iter().find(|r| r.id == reading_id) else { return Vec::new() };
        let Some(log) = readings::main_event(r) else { return Vec::new() };
        let from = log.at_ms - 8 * 86_400_000;
        let meals: Vec<Meal> = g.db.meals.iter().filter(|m| m.eaten_at_ms >= from && m.eaten_at_ms <= log.at_ms).cloned().collect();
        let comps = meal_comps(&meals);
        symptoms::suspects(&log, &comps, &g.db.settings.conditions, &med_doses(&g.db))
    }

    /// Blood pressure and heart lately, and what seems to move them.
    pub fn vitals_summary(&self, now_ms: i64) -> VitalsSummary {
        let g = self.lock();
        let from = now_ms - 91 * 86_400_000;
        let meals: Vec<Meal> = g.db.meals.iter().filter(|m| m.eaten_at_ms >= from).cloned().collect();
        let comps = meal_comps(&meals);
        readings::summary(&g.db.readings, &comps, &med_doses(&g.db), now_ms)
    }

    /// Your gut's pace lately, what you've had that moves it, and what seems
    /// to speed you up or slow you down.
    pub fn motility_report(&self, now_ms: i64) -> MotilityReport {
        let g = self.lock();
        let from = now_ms - 120 * 86_400_000;
        let mut outcomes: Vec<motility::Outcome> = g
            .db
            .readings
            .iter()
            .filter(|r| r.kind == ReadingKind::Bowel && r.at_ms >= from)
            .filter_map(|r| Some(motility::Outcome { at_ms: r.at_ms, bristol: r.bristol?.clamp(1, 7) as f64 }))
            .collect();
        for s in g.db.symptoms.iter().filter(|s| s.at_ms >= from && s.severity >= 4) {
            match s.symptom.as_str() {
                "constipation" => outcomes.push(motility::Outcome { at_ms: s.at_ms, bristol: 1.5 }),
                "diarrhea" => outcomes.push(motility::Outcome { at_ms: s.at_ms, bristol: 6.5 }),
                _ => {}
            }
        }
        outcomes.sort_by_key(|o| o.at_ms);
        let meals: Vec<Meal> = g.db.meals.iter().filter(|m| m.eaten_at_ms >= from - 3 * 86_400_000).cloned().collect();
        let comps = meal_comps(&meals);
        let doses: Vec<symptoms::MedDose> = med_doses(&g.db).into_iter().filter(|d| d.at_ms >= from - 3 * 86_400_000).collect();
        let mine: Vec<String> = g.db.settings.my_meds.iter().map(|m| m.name.clone()).collect();
        motility::report(&outcomes, &comps, &doses, &mine, now_ms)
    }

    // -------------------------------------------------------- products

    pub fn product(&self, barcode: String) -> Option<Product> {
        self.lock().db.products.iter().find(|p| p.barcode == barcode).cloned()
    }

    pub fn save_product(&self, product: Product) -> Result<()> {
        self.change(|db| {
            db.products.retain(|p| p.barcode != product.barcode || product.barcode.is_empty());
            db.products.push(product);
            Ok(())
        })
    }

    // -------------------------------------------------------- data

    pub fn counts(&self) -> Counts {
        let g = self.lock();
        Counts {
            meals: g.db.meals.len() as u32,
            symptoms: g.db.symptoms.len() as u32,
            products: g.db.products.len() as u32,
            meds: g.db.meds.len() as u32,
            readings: g.db.readings.len() as u32,
        }
    }

    pub fn export_json(&self, now_ms: i64) -> Result<String> {
        let g = self.lock();
        let mut db = g.db.clone();
        // The export folder belongs to this phone.
        db.settings.export_uri = String::new();
        Ok(serde_json::to_string(&ExportFile { app: "DietRx".into(), exported_at_ms: now_ms, db })?)
    }

    /// Adds what an export has that isn't here yet, or (with `replace`) swaps everything for it.
    pub fn import_json(&self, text: String, replace: bool) -> Result<ImportResult> {
        let ours = serde_json::from_str::<serde_json::Value>(&text).is_ok_and(|v| v.get("app").and_then(|a| a.as_str()) == Some("DietRx"));
        if !ours {
            return Err(DietError::BadData { msg: "That isn't a DietRx export".into() });
        }
        let file: ExportFile = serde_json::from_str(&text).map_err(|e| DietError::BadData { msg: format!("That export couldn't be read: {e}") })?;
        self.change(|db| Ok(import_into(db, file.db, replace)))
    }
}

/// See `Engine::import_json`.
fn import_into(db: &mut Database, incoming: Database, replace: bool) -> ImportResult {
    let mut r = ImportResult { meals: 0, symptoms: 0, products: 0, meds: 0, readings: 0 };
    if replace {
        let uri = db.settings.export_uri.clone();
        r = ImportResult {
            meals: incoming.meals.len() as u32,
            symptoms: incoming.symptoms.len() as u32,
            products: incoming.products.len() as u32,
            meds: incoming.meds.len() as u32,
            readings: incoming.readings.len() as u32,
        };
        *db = incoming;
        db.settings.export_uri = uri;
    } else {
        for m in incoming.meals {
            if !db.meals.iter().any(|x| x.id == m.id) {
                db.meals.push(m);
                r.meals += 1;
            }
        }
        for s in incoming.symptoms {
            if !db.symptoms.iter().any(|x| x.id == s.id) {
                db.symptoms.push(s);
                r.symptoms += 1;
            }
        }
        for p in incoming.products {
            if !db.products.iter().any(|x| x.barcode == p.barcode) {
                db.products.push(p);
                r.products += 1;
            }
        }
        for m in incoming.meds {
            if !db.meds.iter().any(|x| x.id == m.id) {
                db.meds.push(m);
                r.meds += 1;
            }
        }
        for x in incoming.readings {
            if !db.readings.iter().any(|y| y.id == x.id) {
                db.readings.push(x);
                r.readings += 1;
            }
        }
        for c in incoming.settings.conditions {
            if !db.settings.conditions.iter().any(|x| x.id == c.id) {
                db.settings.conditions.push(c);
            }
        }
        for m in incoming.settings.my_meds {
            if !db.settings.my_meds.iter().any(|x| x.name.eq_ignore_ascii_case(&m.name)) {
                db.settings.my_meds.push(m);
            }
        }
    }
    r
}

fn reading_from(id: String, i: ReadingInput) -> Reading {
    Reading {
        id,
        at_ms: i.at_ms,
        kind: i.kind,
        systolic: i.systolic,
        diastolic: i.diastolic,
        heart_rate: i.heart_rate,
        position: i.position,
        ecg: i.ecg,
        bristol: i.bristol.map(|b| b.clamp(1, 7)),
        notes: i.notes,
    }
}

// ------------------------------------------------------------------ free functions

/// Every medication and supplement on the list, by group then name.
#[uniffi::export]
pub fn med_catalog() -> Vec<MedInfo> {
    let mut v: Vec<MedInfo> = meds::DRUGS
        .iter()
        .map(|d| {
            let c = d.class();
            MedInfo {
                name: d.name.into(),
                aliases: d.aliases.iter().map(|a| a.to_string()).collect(),
                group: c.group.into(),
                class_label: c.label.into(),
                supplement: c.supplement,
                motility: d.motility(),
            }
        })
        .collect();
    v.sort_by(|a, b| {
        let gi = |g: &str| meds::GROUPS.iter().position(|x| *x == g).unwrap_or(99);
        gi(&a.group).cmp(&gi(&b.group)).then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    v
}

#[uniffi::export]
pub fn med_groups() -> Vec<String> {
    meds::GROUPS.iter().map(|g| g.to_string()).collect()
}

/// What's known about a medication or supplement, by any of its names.
#[uniffi::export]
pub fn med_detail(name: String) -> MedDetail {
    let name = name.trim().to_string();
    match meds::lookup(&name) {
        Some(d) => {
            let c = d.class();
            let m = d.motility();
            MedDetail {
                listed_as: if d.name.eq_ignore_ascii_case(&name) { String::new() } else { d.name.into() },
                name,
                known: true,
                class_label: c.label.into(),
                group: c.group.into(),
                supplement: c.supplement,
                motility: m,
                motility_word: meds::motility_word(m).into(),
                motility_why: if m.abs() >= 0.2 { c.motility_why.into() } else { String::new() },
                about: c.about.into(),
                foods: c.foods.iter().map(|f| f.2.to_string()).fold(Vec::new(), |mut v, n| {
                    if !v.contains(&n) {
                        v.push(n);
                    }
                    v
                }),
                side_effects: c.effects.iter().filter_map(|e| symptoms::by_id(e)).map(|s| s.name.to_string()).collect(),
            }
        }
        None => MedDetail {
            name,
            known: false,
            listed_as: String::new(),
            class_label: String::new(),
            group: String::new(),
            supplement: false,
            motility: 0.0,
            motility_word: String::new(),
            motility_why: String::new(),
            about: String::new(),
            foods: Vec::new(),
            side_effects: Vec::new(),
        },
    }
}

/// "Type 4 · Smooth, soft sausage".
#[uniffi::export]
pub fn bristol_label(bristol: u8) -> String {
    let t = bristol.clamp(1, 7);
    format!("Type {t} · {}", readings::bristol_name(t))
}

#[uniffi::export]
pub fn condition_catalog() -> Vec<ConditionInfo> {
    conditions::all()
        .iter()
        .map(|c| ConditionInfo { id: c.id.into(), name: c.name.into(), group: c.group.into(), about: c.about.into() })
        .collect()
}

#[uniffi::export]
pub fn condition_groups() -> Vec<String> {
    conditions::GROUPS.iter().map(|g| g.to_string()).collect()
}

#[uniffi::export]
pub fn symptom_catalog() -> Vec<SymptomInfo> {
    symptoms::SYMPTOMS.iter().map(|s| SymptomInfo { id: s.id.into(), name: s.name.into() }).collect()
}

#[uniffi::export]
pub fn symptom_name(id: String) -> String {
    symptoms::by_id(&id).map(|s| s.name.to_string()).unwrap_or(id)
}

#[uniffi::export]
pub fn parse_label_text(text: String) -> ParsedLabel {
    label::parse_label_text(&text)
}

#[uniffi::export]
pub fn parse_off_product(json: String, barcode: String, now_ms: i64) -> Option<Product> {
    label::parse_off_product(&json, &barcode, now_ms)
}

/// The codes Open Food Facts may list a product under, for the one on the
/// pack: as it is, then as the 12- or 13-digit code it stands for.
#[uniffi::export]
pub fn barcode_spellings(code: String) -> Vec<String> {
    label::barcode_spellings(&code)
}

#[uniffi::export]
pub fn label_from_product(product: Product, servings: f64) -> LabelInput {
    label::label_from_product(&product, servings)
}

/// A menu page's text in reading order, from the lines read off its photo.
#[uniffi::export]
pub fn menu_page_text(lines: Vec<OcrLine>) -> String {
    menu::page_text(&lines)
}

#[uniffi::export]
pub fn food_count() -> u32 {
    kb::kb().foods.len() as u32
}

/// What to avoid, watch and look out for on labels, for one condition.
#[uniffi::export]
pub fn condition_guide(id: String) -> Option<ConditionGuide> {
    let cond = conditions::by_id(&id)?;
    let kb = kb::kb();
    let chosen = [ChosenCondition { id: id.clone(), strictness: Strictness::Standard }];
    let mut avoid = Vec::new();
    let mut caution = Vec::new();
    let mut helpful = Vec::new();
    let mut hidden = Vec::new();
    for (i, f) in kb.foods.iter().enumerate() {
        let item = analyze::Item { food: Some(i), grams: f.serving_g(), ..Default::default() };
        let a = analyze::score(vec![item], Vec::new(), &chosen, None, false);
        let Some(s) = a.scores.first() else { continue };
        let why = s.reasons.iter().filter(|r| !r.benefit).map(|r| r.text.clone()).next().unwrap_or_default();
        let entry = GuideFood { name: f.name.clone(), score: s.score, why };
        if let Some(h) = &f.hidden {
            if s.score >= 3 {
                hidden.push(HiddenName { name: f.name.clone(), also: f.aliases.iter().take(8).cloned().collect(), why: h.clone() });
            }
            continue;
        }
        if f.cap_pct < 100.0 && f.recipe.is_empty() {
            // Additives and label-only ingredients: not foods to list.
            continue;
        }
        match s.score {
            7..=10 => avoid.push(entry),
            4..=6 => caution.push(entry),
            _ => {
                if let Some(b) = s.reasons.iter().find(|r| r.benefit) {
                    helpful.push(GuideFood { name: f.name.clone(), score: s.score, why: b.text.clone() });
                }
            }
        }
    }
    avoid.sort_by(|a, b| b.score.cmp(&a.score).then(a.name.cmp(&b.name)));
    caution.sort_by(|a, b| b.score.cmp(&a.score).then(a.name.cmp(&b.name)));
    Some(ConditionGuide { id, name: cond.name.into(), about: cond.about.into(), avoid, caution, helpful, hidden })
}

/// "dietrx-backup-2026-11-28-1405.json"
#[uniffi::export]
pub fn export_file_name(kind: String, now_ms: i64, offset_min: i32) -> String {
    let t = now_ms / 1000 + offset_min as i64 * 60;
    let days = t.div_euclid(86_400);
    let secs = t.rem_euclid(86_400);
    // Civil date from days since 1970 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("dietrx-{kind}-{y:04}-{m:02}-{d:02}-{:02}{:02}.json", secs / 3600, (secs % 3600) / 60)
}
