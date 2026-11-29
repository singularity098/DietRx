//! Symptoms, and linking them to what was eaten before.
//!
//! Each symptom has a window after eating in which food usually sets it off
//! (reflux within a few hours, a migraine up to a day later, a gout flare
//! up to two days) and the triggers known to cause it. For one logged
//! symptom, the meals in its window are ranked by how much of those
//! triggers they carried. Over many logs, a trigger or food that's followed
//! by the symptom far more often than other meals becomes a pattern.

use crate::model::{ChosenCondition, Meal, SymptomLog};
use crate::triggers::{Comp, T};

#[derive(Debug)]
pub struct SymptomDef {
    pub id: &'static str,
    pub name: &'static str,
    /// How it's said in a sentence: "a headache", "bloating".
    pub phrase: &'static str,
    pub min_h: f64,
    pub max_h: f64,
    pub weights: &'static [(T, f64)],
    /// Can come from caffeine withdrawal.
    pub withdrawal: bool,
}

use T::*;

pub const SYMPTOMS: &[SymptomDef] = &[
    SymptomDef { id: "headache", name: "Headache / migraine", phrase: "headaches", min_h: 0.25, max_h: 24.0, withdrawal: true,
        weights: &[(Glutamate, 1.0), (GluAdded, 0.6), (Nucleotide, 0.3), (Tyramine, 1.0), (Histamine, 0.9), (Liberator, 0.4), (Dao, 0.3), (Nitrite, 0.9), (Aspartame, 0.6), (Alcohol, 0.8), (Sulfite, 0.4), (Cocoa, 0.3)] },
    SymptomDef { id: "bloating", name: "Bloating", phrase: "bloating", min_h: 0.5, max_h: 12.0, withdrawal: false,
        weights: &[(Fructan, 1.0), (Gos, 1.0), (Lactose, 0.9), (Fructose, 0.8), (Sorbitol, 0.9), (Mannitol, 0.9), (Polyol, 0.8), (Prebiotic, 1.0), (Fiber, 0.3), (Carbonation, 0.5), (Sulfur, 0.4), (Gluten, 0.3)] },
    SymptomDef { id: "gas", name: "Gas", phrase: "gas", min_h: 1.0, max_h: 16.0, withdrawal: false,
        weights: &[(Fructan, 1.0), (Gos, 1.0), (Lactose, 0.8), (Fructose, 0.7), (Sorbitol, 0.8), (Mannitol, 0.8), (Polyol, 0.8), (Prebiotic, 1.0), (Fiber, 0.4), (Sulfur, 0.8), (Carbonation, 0.4)] },
    SymptomDef { id: "abdominal_pain", name: "Stomach pain / cramps", phrase: "stomach pain", min_h: 0.5, max_h: 12.0, withdrawal: false,
        weights: &[(Fructan, 0.8), (Gos, 0.8), (Lactose, 0.8), (Fructose, 0.6), (Sorbitol, 0.7), (Mannitol, 0.7), (Polyol, 0.7), (Prebiotic, 0.8), (Fat, 0.4), (Capsaicin, 0.5), (Gluten, 0.6), (Alcohol, 0.4)] },
    SymptomDef { id: "diarrhea", name: "Diarrhoea", phrase: "diarrhoea", min_h: 0.5, max_h: 24.0, withdrawal: false,
        weights: &[(Lactose, 1.0), (Sorbitol, 0.9), (Mannitol, 0.8), (Polyol, 0.9), (Fructose, 0.9), (Fructan, 0.6), (Caffeine, 0.5), (Coffee, 0.4), (Fat, 0.5), (Capsaicin, 0.6), (Alcohol, 0.5), (Gluten, 0.6), (Sulfur, 0.5)] },
    SymptomDef { id: "constipation", name: "Constipation", phrase: "constipation", min_h: 6.0, max_h: 72.0, withdrawal: false,
        weights: &[(Gluten, 0.3), (Dairy, 0.3), (Fat, 0.2)] },
    SymptomDef { id: "nausea", name: "Nausea", phrase: "nausea", min_h: 0.25, max_h: 8.0, withdrawal: false,
        weights: &[(Fat, 0.6), (Alcohol, 0.7), (Histamine, 0.6), (Kcal, 0.4), (Capsaicin, 0.3)] },
    SymptomDef { id: "reflux", name: "Heartburn / reflux", phrase: "reflux", min_h: 0.0, max_h: 4.0, withdrawal: false,
        weights: &[(Fat, 0.8), (Caffeine, 0.6), (Coffee, 0.5), (Cocoa, 0.7), (Mint, 0.8), (Alcohol, 0.8), (Acidic, 0.7), (Capsaicin, 0.8), (Carbonation, 0.6), (Allium, 0.4), (Kcal, 0.6)] },
    SymptomDef { id: "palpitations", name: "Palpitations / racing heart", phrase: "palpitations", min_h: 0.0, max_h: 8.0, withdrawal: true,
        weights: &[(Caffeine, 1.0), (Stimulant, 1.0), (Alcohol, 0.9), (Gl, 0.4), (Kcal, 0.4), (Glutamate, 0.4), (Tyramine, 0.4), (Licorice, 0.6), (Histamine, 0.4), (Sodium, 0.2)] },
    SymptomDef { id: "dizziness", name: "Dizziness / lightheaded", phrase: "dizziness", min_h: 0.25, max_h: 4.0, withdrawal: false,
        weights: &[(Gl, 0.8), (Kcal, 0.7), (Alcohol, 0.8), (Caffeine, 0.3)] },
    SymptomDef { id: "low_sugar", name: "Shaky / low blood sugar", phrase: "low blood sugar", min_h: 1.0, max_h: 5.0, withdrawal: false,
        weights: &[(Gl, 1.0), (Added, 0.8), (Alcohol, 0.7)] },
    SymptomDef { id: "fatigue", name: "Fatigue / energy crash", phrase: "fatigue", min_h: 0.5, max_h: 8.0, withdrawal: true,
        weights: &[(Gl, 0.8), (Kcal, 0.6), (Gluten, 0.4), (Alcohol, 0.6), (Histamine, 0.5)] },
    SymptomDef { id: "brain_fog", name: "Brain fog", phrase: "brain fog", min_h: 0.5, max_h: 24.0, withdrawal: true,
        weights: &[(Gl, 0.6), (Gluten, 0.5), (Histamine, 0.6), (Glutamate, 0.4), (Alcohol, 0.6), (Aspartame, 0.3)] },
    SymptomDef { id: "flushing", name: "Flushing / hives / itching", phrase: "flushing or hives", min_h: 0.0, max_h: 4.0, withdrawal: false,
        weights: &[(Histamine, 1.0), (Liberator, 0.8), (Alcohol, 0.8), (Dao, 0.5), (Sulfite, 0.6), (Glutamate, 0.5), (Nitrite, 0.3), (Capsaicin, 0.4)] },
    SymptomDef { id: "congestion", name: "Congestion / sinus pressure", phrase: "congestion", min_h: 0.0, max_h: 4.0, withdrawal: false,
        weights: &[(Histamine, 0.9), (Liberator, 0.6), (Alcohol, 0.8), (Sulfite, 0.7), (Salicylate, 0.4), (Dairy, 0.2), (Capsaicin, 0.4)] },
    // Outbreaks follow a trigger by a day or more (blisters come after
    // a tingle); the arginine link is what diet can show.
    SymptomDef { id: "cold_sore", name: "Cold sore", phrase: "cold sores", min_h: 12.0, max_h: 72.0, withdrawal: false,
        weights: &[(ArgExcess, 1.0)] },
    SymptomDef { id: "joint_pain", name: "Joint pain / gout flare", phrase: "joint pain", min_h: 6.0, max_h: 48.0, withdrawal: false,
        weights: &[(Purine, 1.0), (Alcohol, 0.8), (Fructose, 0.5), (Added, 0.3), (Nightshade, 0.3), (Gluten, 0.3)] },
    SymptomDef { id: "anxiety", name: "Jittery / anxious", phrase: "jitters", min_h: 0.0, max_h: 6.0, withdrawal: false,
        weights: &[(Caffeine, 1.0), (Stimulant, 1.0), (Gl, 0.4), (Glutamate, 0.3), (Alcohol, 0.3)] },
    SymptomDef { id: "insomnia", name: "Poor sleep", phrase: "poor sleep", min_h: 2.0, max_h: 14.0, withdrawal: false,
        weights: &[(Caffeine, 1.0), (Stimulant, 1.0), (Alcohol, 0.6), (Kcal, 0.3), (Capsaicin, 0.2), (Tyramine, 0.3)] },
    SymptomDef { id: "other", name: "Something else", phrase: "the symptom", min_h: 0.0, max_h: 24.0, withdrawal: false, weights: &[] },
];

pub fn by_id(id: &str) -> Option<&'static SymptomDef> {
    SYMPTOMS.iter().find(|s| s.id == id)
}

/// The amount that counts as a real dose of each trigger, for weighing.
fn scale(t: T) -> f64 {
    match t {
        Fructan => 0.4,
        Gos => 0.3,
        Lactose => 5.0,
        Fructose => 0.6,
        Sorbitol | Mannitol => 0.4,
        Polyol => 0.6,
        Prebiotic => 1.0,
        Fiber => 10.0,
        Glutamate => 600.0,
        Tyramine => 6.0,
        Aspartame => 100.0,
        Alcohol => 14.0,
        Caffeine => 150.0,
        Gl => 20.0,
        Added => 25.0,
        Kcal => 900.0,
        Fat => 30.0,
        Purine => 250.0,
        Sodium => 1000.0,
        Gluten => 50.0,
        Salicylate => 3.0,
        ArgExcess => 400.0,
        _ => 1.0,
    }
}

pub fn dose(t: T, load: f64) -> f64 {
    let x = match t {
        Kcal => (load - 500.0).max(0.0),
        Fat => (load - 10.0).max(0.0),
        ArgExcess => (load - 100.0).max(0.0),
        _ => load,
    };
    1.0 - 0.5f64.powf(x / scale(t))
}

pub struct MealComp<'a> {
    pub meal: &'a Meal,
    pub name: String,
    pub total: Comp,
    /// (food name, its composition)
    pub parts: Vec<(String, Comp)>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Suspect {
    /// Empty for caffeine withdrawal.
    pub meal_id: String,
    pub meal_name: String,
    pub eaten_at_ms: i64,
    pub hours_before: f64,
    /// 0–1: how strongly the meal fits.
    pub strength: f64,
    /// "histamine: bone broth, fish sauce"
    pub triggers: Vec<String>,
}

fn harms_for_user(t: T, chosen: &[ChosenCondition]) -> bool {
    chosen.iter().filter_map(|c| crate::conditions::by_id(&c.id)).any(|c| c.rules.iter().any(|r| r.t == t && r.max > 0.0))
}

pub fn suspects(log: &SymptomLog, meals: &[MealComp], chosen: &[ChosenCondition]) -> Vec<Suspect> {
    let Some(def) = by_id(&log.symptom) else { return Vec::new() };
    let mut out = Vec::new();
    let h = 3_600_000.0;
    for m in meals {
        let dt = (log.at_ms - m.meal.eaten_at_ms) as f64 / h;
        if dt < def.min_h * 0.5 || dt > def.max_h {
            continue;
        }
        let mut contribs: Vec<(T, f64)> = Vec::new();
        for &(t, w) in def.weights {
            let d = dose(t, m.total.get(t));
            if d < 0.15 {
                continue;
            }
            let boost = if harms_for_user(t, chosen) { 1.25 } else { 1.0 };
            contribs.push((t, w * d * boost));
        }
        if contribs.is_empty() {
            continue;
        }
        contribs.sort_by(|a, b| b.1.total_cmp(&a.1));
        // Mostly the strongest trigger, plus a little for each other one.
        let strength = (contribs[0].1 + contribs.iter().skip(1).map(|c| c.1 * 0.3).sum::<f64>()).min(1.0);
        if strength < 0.2 {
            continue;
        }
        let triggers = contribs
            .iter()
            .take(3)
            .map(|(t, _)| {
                let mut from: Vec<(&str, f64)> = m.parts.iter().map(|(n, c)| (n.as_str(), c.get(*t))).filter(|(_, v)| *v > 0.0).collect();
                from.sort_by(|a, b| b.1.total_cmp(&a.1));
                let names: Vec<&str> = from.iter().take(3).map(|f| f.0).collect();
                if names.is_empty() {
                    crate::triggers::info(*t).label.to_string()
                } else {
                    format!("{}: {}", crate::triggers::info(*t).label, names.join(", "))
                }
            })
            .collect();
        out.push(Suspect {
            meal_id: m.meal.id.clone(),
            meal_name: m.name.clone(),
            eaten_at_ms: m.meal.eaten_at_ms,
            hours_before: dt.max(0.0),
            strength,
            triggers,
        });
    }
    if def.withdrawal {
        if let Some(s) = withdrawal(log.at_ms, meals) {
            out.push(s);
        }
    }
    out.sort_by(|a, b| b.strength.total_cmp(&a.strength));
    out.truncate(4);
    out
}

/// Caffeine well below the usual in the day before: withdrawal.
fn withdrawal(at_ms: i64, meals: &[MealComp]) -> Option<Suspect> {
    let day = 86_400_000i64;
    let sum = |from: i64, to: i64| -> f64 {
        meals.iter().filter(|m| m.meal.eaten_at_ms >= from && m.meal.eaten_at_ms < to).map(|m| m.total.get(Caffeine)).sum()
    };
    let usual = sum(at_ms - 8 * day, at_ms - day) / 7.0;
    let recent = sum(at_ms - day, at_ms);
    if usual >= 100.0 && recent < usual * 0.4 {
        return Some(Suspect {
            meal_id: String::new(),
            meal_name: "Caffeine withdrawal".into(),
            eaten_at_ms: at_ms,
            hours_before: 0.0,
            strength: (0.5 + (1.0 - recent / usual) * 0.4).min(0.95),
            triggers: vec![format!(
                "You've been having about {:.0} mg of caffeine a day, but only {:.0} mg in the 24 hours before. Withdrawal peaks 1–2 days after cutting back.",
                usual, recent
            )],
        });
    }
    None
}

#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum PatternKind {
    Trigger,
    Food,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Pattern {
    pub symptom: String,
    pub symptom_name: String,
    pub kind: PatternKind,
    /// "histamine" or "pho".
    pub subject: String,
    pub with_hits: u32,
    pub with_total: u32,
    pub without_hits: u32,
    pub without_total: u32,
    pub lift: f64,
    pub text: String,
}

pub fn patterns(logs: &[SymptomLog], meals: &[MealComp]) -> Vec<Pattern> {
    let h = 3_600_000.0;
    let mut out = Vec::new();
    if logs.is_empty() {
        return out;
    }
    let first = logs.iter().map(|l| l.at_ms).min().unwrap_or(0) - 2 * 86_400_000;
    let last = logs.iter().map(|l| l.at_ms).max().unwrap_or(0);
    let window: Vec<&MealComp> = meals.iter().filter(|m| m.meal.eaten_at_ms >= first && m.meal.eaten_at_ms <= last).collect();
    if window.len() < 4 {
        return out;
    }
    for def in SYMPTOMS {
        let episodes: Vec<i64> = logs.iter().filter(|l| l.symptom == def.id && l.severity >= 4).map(|l| l.at_ms).collect();
        if episodes.len() < 2 {
            continue;
        }
        let followed: Vec<bool> = window
            .iter()
            .map(|m| {
                episodes.iter().any(|&e| {
                    let dt = (e - m.meal.eaten_at_ms) as f64 / h;
                    dt >= def.min_h * 0.5 && dt <= def.max_h
                })
            })
            .collect();
        let mut consider = |kind: PatternKind, subject: String, exposed: Vec<bool>, min_hits: u32| {
            let (mut a, mut n1, mut b, mut n0) = (0u32, 0u32, 0u32, 0u32);
            for (e, f) in exposed.iter().zip(&followed) {
                if *e {
                    n1 += 1;
                    a += *f as u32;
                } else {
                    n0 += 1;
                    b += *f as u32;
                }
            }
            if a < min_hits || n1 < 2 {
                return;
            }
            let lift = ((a as f64 + 0.5) / (n1 as f64 + 1.0)) / ((b as f64 + 0.5) / (n0 as f64 + 1.0));
            if lift < 1.5 || (a as f64) < n1 as f64 * 0.4 {
                return;
            }
            let lag = if def.max_h <= 6.0 { format!("within {:.0} hours", def.max_h) } else { format!("within {:.0} hours", def.max_h) };
            let text = format!(
                "{} followed {} of {} meals with {} ({}), compared with {} of {} other meals.",
                cap(def.phrase),
                a,
                n1,
                subject,
                lag,
                b,
                n0
            );
            out.push(Pattern {
                symptom: def.id.into(),
                symptom_name: def.name.into(),
                kind,
                subject,
                with_hits: a,
                with_total: n1,
                without_hits: b,
                without_total: n0,
                lift,
                text,
            });
        };
        for &(t, _) in def.weights {
            let exposed: Vec<bool> = window.iter().map(|m| dose(t, m.total.get(t)) >= 0.35).collect();
            consider(PatternKind::Trigger, crate::triggers::info(t).label.to_string(), exposed, 2);
        }
        let mut foods: Vec<String> = window.iter().flat_map(|m| m.parts.iter().map(|p| p.0.clone())).collect();
        foods.sort();
        foods.dedup();
        for f in foods {
            let exposed: Vec<bool> = window.iter().map(|m| m.parts.iter().any(|p| p.0 == f)).collect();
            consider(PatternKind::Food, f, exposed, 2);
        }
    }
    out.sort_by(|a, b| {
        let s = |p: &Pattern| p.with_hits as f64 * p.lift.ln();
        s(b).total_cmp(&s(a))
    });
    // Triggers that always came together (glutamate and added glutamate in
    // the same pho) tell the same story: keep one trigger and one food of each.
    let mut seen: Vec<(String, u32, u32, u32, u32, bool)> = Vec::new();
    out.retain(|p| {
        let key = (p.symptom.clone(), p.with_hits, p.with_total, p.without_hits, p.without_total, p.kind == PatternKind::Food);
        if seen.contains(&key) {
            false
        } else {
            seen.push(key);
            true
        }
    });
    out.truncate(16);
    out
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}
