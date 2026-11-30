//! What DietRx keeps (settings, meals, symptoms, scanned products) and what
//! it tells the app. The database is JSON and doubles as the export format:
//! only ever add fields (with serde defaults), never rename them.

use serde::{Deserialize, Serialize};

pub use crate::menu::Coverage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, uniffi::Enum)]
#[serde(rename_all = "snake_case")]
pub enum Contrast {
    #[default]
    Standard,
    High,
    Maximum,
}

/// How strictly a condition is scored: Relaxed doubles the amounts it takes
/// to do harm (for a mild sensitivity), Strict cuts them (for a severe one).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, uniffi::Enum)]
#[serde(rename_all = "snake_case")]
pub enum Strictness {
    Relaxed,
    #[default]
    Standard,
    Strict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, uniffi::Enum)]
#[serde(rename_all = "snake_case")]
pub enum MealKind {
    Breakfast,
    Lunch,
    Dinner,
    #[default]
    Snack,
    Drink,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, uniffi::Record)]
pub struct ChosenCondition {
    pub id: String,
    #[serde(default)]
    pub strictness: Strictness,
}

fn default_theme() -> String {
    "Carrot".into()
}
fn default_keep() -> u32 {
    10
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, uniffi::Record)]
pub struct Settings {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub contrast: Contrast,
    /// The conditions and diets to score meals for.
    #[serde(default)]
    pub conditions: Vec<ChosenCondition>,
    /// The export folder (a document tree URI), or empty.
    #[serde(default)]
    pub export_uri: String,
    #[serde(default)]
    pub auto_export: bool,
    /// How many automatic exports of each kind (after a change, daily) to keep.
    #[serde(default = "default_keep")]
    pub auto_export_keep: u32,
    /// Export once a day, whether or not the app is opened.
    #[serde(default)]
    pub daily_export: bool,
    /// The welcome (and its disclaimer) has been seen.
    #[serde(default)]
    pub onboarded: bool,
    /// Look products up on Open Food Facts when a barcode is scanned.
    #[serde(default = "yes")]
    pub online_lookup: bool,
    /// The medications and supplements taken routinely, for logging in one
    /// tap and for checking meals against.
    #[serde(default)]
    pub my_meds: Vec<MyMed>,
}

/// A medication or supplement taken routinely.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, uniffi::Record)]
pub struct MyMed {
    /// As chosen from the list ("Metformin") or typed ("Grandma's tonic").
    pub name: String,
    /// "500 mg twice a day", or empty.
    #[serde(default)]
    pub dose: String,
}

fn yes() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: default_theme(),
            contrast: Contrast::Standard,
            conditions: Vec::new(),
            export_uri: String::new(),
            auto_export: false,
            auto_export_keep: default_keep(),
            daily_export: false,
            onboarded: false,
            online_lookup: true,
            my_meds: Vec::new(),
        }
    }
}

/// A nutrition panel's numbers, per serving. Any can be missing.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, uniffi::Record)]
pub struct NutritionFacts {
    #[serde(default)]
    pub kcal: Option<f64>,
    #[serde(default)]
    pub carbs_g: Option<f64>,
    #[serde(default)]
    pub sugar_g: Option<f64>,
    #[serde(default)]
    pub added_sugar_g: Option<f64>,
    #[serde(default)]
    pub fiber_g: Option<f64>,
    #[serde(default)]
    pub fat_g: Option<f64>,
    #[serde(default)]
    pub protein_g: Option<f64>,
    #[serde(default)]
    pub sodium_mg: Option<f64>,
    #[serde(default)]
    pub potassium_mg: Option<f64>,
    #[serde(default)]
    pub caffeine_mg: Option<f64>,
}

impl NutritionFacts {
    pub fn is_empty(&self) -> bool {
        *self == NutritionFacts::default()
    }
}

/// A packaged food to analyse: from a barcode, a photo of the label, or typed in.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, uniffi::Record)]
pub struct LabelInput {
    #[serde(default)]
    pub product_name: String,
    #[serde(default)]
    pub brand: String,
    #[serde(default)]
    pub barcode: String,
    #[serde(default)]
    pub ingredients_text: String,
    /// Per serving.
    #[serde(default)]
    pub nutrition: NutritionFacts,
    #[serde(default)]
    pub serving_g: Option<f64>,
    /// How many servings were (or will be) eaten.
    #[serde(default = "one")]
    pub servings: f64,
    /// Allergens the label declares ("Contains: wheat, milk"), as words.
    #[serde(default)]
    pub allergens: Vec<String>,
}

fn one() -> f64 {
    1.0
}

/// A product found by its barcode (Open Food Facts), kept for next time.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, uniffi::Record)]
pub struct Product {
    pub barcode: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub brand: String,
    #[serde(default)]
    pub ingredients_text: String,
    /// Per serving (per 100 g when the serving isn't known).
    #[serde(default)]
    pub nutrition: NutritionFacts,
    #[serde(default)]
    pub serving_g: Option<f64>,
    #[serde(default)]
    pub serving_label: String,
    #[serde(default)]
    pub allergens: Vec<String>,
    #[serde(default)]
    pub traces: Vec<String>,
    /// Open Food Facts' labels: "vegan", "gluten-free", ...
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default)]
    pub image_url: String,
    #[serde(default)]
    pub fetched_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, uniffi::Record)]
pub struct Meal {
    pub id: String,
    pub eaten_at_ms: i64,
    #[serde(default)]
    pub kind: MealKind,
    /// A name for it (defaults to the foods found).
    #[serde(default)]
    pub name: String,
    /// What was eaten, as typed: "2 slices whole wheat toast with butter".
    #[serde(default)]
    pub text: String,
    /// A packaged food, when it came from a label.
    #[serde(default)]
    pub label: Option<LabelInput>,
    #[serde(default)]
    pub notes: String,
}

/// What a new or edited meal is.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MealInput {
    pub eaten_at_ms: i64,
    pub kind: MealKind,
    pub name: String,
    pub text: String,
    pub label: Option<LabelInput>,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, uniffi::Record)]
pub struct SymptomLog {
    pub id: String,
    pub at_ms: i64,
    /// A symptom id (see `symptoms.rs`).
    pub symptom: String,
    /// 0 (none) to 10 (worst).
    pub severity: u8,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SymptomInput {
    pub at_ms: i64,
    pub symptom: String,
    pub severity: u8,
    pub notes: String,
}

/// A dose of a medication or supplement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, uniffi::Record)]
pub struct MedLog {
    pub id: String,
    pub at_ms: i64,
    /// From the list or typed: anything not on the list is kept as typed.
    pub name: String,
    #[serde(default)]
    pub dose: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MedInput {
    pub at_ms: i64,
    pub name: String,
    pub dose: String,
    pub notes: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, uniffi::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReadingKind {
    #[default]
    BloodPressure,
    Ecg,
    /// A bowel movement, by the Bristol stool scale.
    Bowel,
}

/// How the body was when a blood pressure or heart rate was taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, uniffi::Enum)]
#[serde(rename_all = "snake_case")]
pub enum Position {
    #[default]
    Unknown,
    Lying,
    Sitting,
    Standing,
}

/// What an ECG (a watch, a KardiaMobile, or a clinic's) said.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, uniffi::Enum)]
#[serde(rename_all = "snake_case")]
pub enum EcgResult {
    #[default]
    Unknown,
    SinusRhythm,
    #[serde(rename = "afib")]
    AFib,
    /// Extra or skipped beats (PVCs, PACs, ectopics).
    ExtraBeats,
    LowHeartRate,
    HighHeartRate,
    Inconclusive,
    Other,
}

/// A measurement: blood pressure, an ECG, or a bowel movement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, uniffi::Record)]
pub struct Reading {
    pub id: String,
    pub at_ms: i64,
    pub kind: ReadingKind,
    #[serde(default)]
    pub systolic: Option<u32>,
    #[serde(default)]
    pub diastolic: Option<u32>,
    /// Beats a minute.
    #[serde(default)]
    pub heart_rate: Option<u32>,
    #[serde(default)]
    pub position: Position,
    #[serde(default)]
    pub ecg: EcgResult,
    /// Bristol stool scale, 1 (hard lumps) to 7 (watery).
    #[serde(default)]
    pub bristol: Option<u8>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ReadingInput {
    pub at_ms: i64,
    pub kind: ReadingKind,
    pub systolic: Option<u32>,
    pub diastolic: Option<u32>,
    pub heart_rate: Option<u32>,
    pub position: Position,
    pub ecg: EcgResult,
    pub bristol: Option<u8>,
    pub notes: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Database {
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub meals: Vec<Meal>,
    #[serde(default)]
    pub symptoms: Vec<SymptomLog>,
    #[serde(default)]
    pub products: Vec<Product>,
    #[serde(default)]
    pub meds: Vec<MedLog>,
    #[serde(default)]
    pub readings: Vec<Reading>,
}

// ------------------------------------------------------------------ analysis

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Level {
    /// 1–3
    Fine,
    /// 4–6
    Caution,
    /// 7–10
    Avoid,
}

pub fn level_of(score: u8) -> Level {
    match score {
        0..=3 => Level::Fine,
        4..=6 => Level::Caution,
        _ => Level::Avoid,
    }
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Reason {
    /// What it is: "fructans (a FODMAP)".
    pub text: String,
    /// Where it comes from: "garlic (2 g), onion (40 g)".
    pub detail: String,
    /// Points it adds (or takes off, for a benefit).
    pub points: f64,
    pub benefit: bool,
    /// It comes from an ingredient whose name hides it.
    pub hidden: bool,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ConditionScore {
    pub id: String,
    pub name: String,
    /// 1 (no concern) to 10 (very likely to cause trouble).
    pub score: u8,
    pub exact: f64,
    pub level: Level,
    pub reasons: Vec<Reason>,
    pub notes: Vec<String>,
    pub swaps: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct AnalyzedItem {
    /// The words it was found from.
    pub phrase: String,
    pub food: String,
    pub grams: f64,
    /// "2 slices", "a splash", "1.5 servings".
    pub amount: String,
    /// What a dish is made of, as DietRx counts it.
    pub parts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct HiddenFinding {
    /// As written: "autolyzed yeast extract".
    pub ingredient: String,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq, Default, uniffi::Record)]
pub struct Totals {
    pub kcal: f64,
    pub carbs_g: f64,
    pub sugar_g: f64,
    pub added_sugar_g: f64,
    pub sucrose_g: f64,
    pub fiber_g: f64,
    pub fat_g: f64,
    pub protein_g: f64,
    pub sodium_mg: f64,
    pub potassium_mg: f64,
    pub caffeine_mg: f64,
    pub alcohol_g: f64,
    pub glycemic_load: f64,
    pub net_carbs_g: f64,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MealAnalysis {
    /// A name from what was found: "Whole wheat bread, butter".
    pub title: String,
    pub items: Vec<AnalyzedItem>,
    /// Words that didn't match any food.
    pub unrecognized: Vec<String>,
    /// How much of what was typed DietRx recognised: with some of it unknown,
    /// the scores only cover the part it found.
    pub coverage: Coverage,
    /// The chosen conditions, worst first.
    pub scores: Vec<ConditionScore>,
    /// The worst score (1 with no conditions chosen or nothing found).
    pub overall: u8,
    pub totals: Totals,
    /// "Very high in sugar: 48 g (12 teaspoons)".
    pub dose_notes: Vec<String>,
    /// A food that helps one of your conditions and harms another.
    pub tradeoffs: Vec<String>,
    pub hidden: Vec<HiddenFinding>,
    /// Worth knowing about the foods in it.
    pub notes: Vec<String>,
    /// What in it speeds the gut up or slows it down.
    pub motility: Vec<MotilityNote>,
    /// How it goes with the medications you take.
    pub med_notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Motility {
    /// Speeds the gut up (a prokinetic, a laxative, loose stools).
    Speeds,
    /// Slows it down (constipating, slower stomach emptying).
    Slows,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MotilityNote {
    pub direction: Motility,
    /// "coffee", "sugar alcohols".
    pub label: String,
    /// Where it comes from: "prunes (5.9 g), sugar-free gum (2 g)".
    pub detail: String,
    pub why: String,
    /// 0–1.
    pub strength: f64,
}
