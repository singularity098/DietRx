//! Readings: blood pressure, ECGs and bowel movements. What one reading
//! means, how they turn into events for linking to meals and medications,
//! and what meals and medications seem to do to them.
//!
//! Blood pressure categories: the 2017 ACC/AHA guideline (normal under
//! 120/80, elevated 120–129 and under 80, stage 1 130–139 or 80–89, stage 2
//! 140+ or 90+, a crisis over 180 and/or 120) and the AHA's advice for a
//! very high reading. Standing up: POTS is a sustained heart-rate rise of
//! 30 bpm or more (40 for 12–19 year olds) within 10 minutes of standing
//! without orthostatic hypotension (a fall of 20/10 mmHg or more within 3
//! minutes) — Sheldon et al., Heart Rhythm 2015. Bowel movements: the
//! Bristol stool scale (Lewis & Heaton 1997), types 1–2 slow transit, 6–7
//! fast.

use crate::model::{EcgResult, Level, Position, Reading, ReadingKind, SymptomLog};
use crate::symptoms::{MealComp, MedDose};
use crate::triggers::T;

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ReadingView {
    pub reading: Reading,
    /// "128/82 · pulse 72", "Sinus rhythm · 68 bpm", "Type 4".
    pub title: String,
    /// "Stage 1 high", "Normal", "Atrial fibrillation", "Constipation".
    pub category: String,
    pub level: Level,
    /// What it means, and what to do: information, not a diagnosis.
    pub advice: Vec<String>,
}

pub fn bristol_name(t: u8) -> &'static str {
    match t {
        1 => "Separate hard lumps",
        2 => "Lumpy, sausage-shaped",
        3 => "Sausage with cracks",
        4 => "Smooth, soft sausage",
        5 => "Soft blobs, clear edges",
        6 => "Mushy, ragged pieces",
        _ => "Watery, no solid pieces",
    }
}

pub fn ecg_name(e: EcgResult) -> &'static str {
    match e {
        EcgResult::Unknown => "ECG",
        EcgResult::SinusRhythm => "Sinus rhythm",
        EcgResult::AFib => "Atrial fibrillation",
        EcgResult::ExtraBeats => "Extra beats",
        EcgResult::LowHeartRate => "Low heart rate",
        EcgResult::HighHeartRate => "High heart rate",
        EcgResult::Inconclusive => "Inconclusive",
        EcgResult::Other => "Other result",
    }
}

fn position_word(p: Position) -> &'static str {
    match p {
        Position::Unknown => "",
        Position::Lying => "lying",
        Position::Sitting => "sitting",
        Position::Standing => "standing",
    }
}

enum Bp {
    Crisis,
    Stage2,
    Stage1,
    Elevated,
    Normal,
    Low,
}

fn bp_class(sys: u32, dia: u32) -> Bp {
    if sys > 180 || dia > 120 {
        Bp::Crisis
    } else if sys >= 140 || dia >= 90 {
        Bp::Stage2
    } else if sys >= 130 || dia >= 80 {
        Bp::Stage1
    } else if sys < 90 || dia < 60 {
        Bp::Low
    } else if sys >= 120 {
        Bp::Elevated
    } else {
        Bp::Normal
    }
}

const ONE_READING: &str = "One reading isn't a diagnosis: blood pressure moves through the day. For a fair picture, sit quietly for 5 minutes, take two readings a minute apart, morning and evening, for a week, and share them with your doctor.";

/// What one reading means. `others` are the readings around it (for the
/// change on standing up).
pub fn view(r: &Reading, others: &[Reading]) -> ReadingView {
    let mut advice = Vec::new();
    let (title, category, level) = match r.kind {
        ReadingKind::BloodPressure => {
            let pulse = r.heart_rate.map(|h| format!(" · pulse {h}")).unwrap_or_default();
            let pos = match position_word(r.position) {
                "" => String::new(),
                w => format!(" · {w}"),
            };
            match (r.systolic, r.diastolic) {
                (Some(s), Some(d)) => {
                    let (cat, level) = match bp_class(s, d) {
                        Bp::Crisis => {
                            advice.push("Very high. Rest for 5 minutes and measure again. If it's still over 180/120, contact your doctor straight away; with chest pain, shortness of breath, back pain, numbness or weakness, a change in vision or trouble speaking, call emergency services (American Heart Association).".to_string());
                            ("Severe (crisis range)", Level::Avoid)
                        }
                        Bp::Stage2 => {
                            advice.push(format!("In the stage 2 range (140/90 or more). {ONE_READING}"));
                            ("Stage 2 high", Level::Avoid)
                        }
                        Bp::Stage1 => {
                            advice.push(format!("In the stage 1 range (130–139 or 80–89). {ONE_READING}"));
                            ("Stage 1 high", Level::Caution)
                        }
                        Bp::Elevated => {
                            advice.push("Elevated (120–129 over less than 80): less salt, more potassium-rich food, activity and less alcohol all bring it down.".to_string());
                            ("Elevated", Level::Caution)
                        }
                        Bp::Low => {
                            advice.push("Low (under 90/60). Low blood pressure matters mostly with symptoms — dizziness, blurred vision, fainting — when it's worth telling your doctor. With POTS or orthostatic hypotension, fluids and salt usually help (ask first if you have high blood pressure too).".to_string());
                            ("Low", Level::Caution)
                        }
                        Bp::Normal => ("Normal", Level::Fine),
                    };
                    (format!("{s}/{d}{pulse}{pos}"), cat.to_string(), level)
                }
                _ => (format!("Heart rate{pulse}{pos}"), String::new(), Level::Fine),
            }
        }
        ReadingKind::Ecg => {
            let hr = r.heart_rate.map(|h| format!(" · {h} bpm")).unwrap_or_default();
            let level = match r.ecg {
                EcgResult::SinusRhythm => Level::Fine,
                EcgResult::AFib => {
                    advice.push("Atrial fibrillation was recorded. If it's new to you, contact your doctor soon; with chest pain, fainting, severe breathlessness or signs of a stroke (face drooping, arm weakness, trouble speaking), call emergency services. A watch or handheld ECG is a screening tool, not a diagnosis.".to_string());
                    Level::Avoid
                }
                EcgResult::ExtraBeats => {
                    advice.push("Occasional extra beats are common and usually harmless; tell your doctor if they're frequent, new, or come with dizziness, fainting or chest pain. Caffeine, alcohol, poor sleep and stress can bring them on.".to_string());
                    Level::Caution
                }
                EcgResult::LowHeartRate => {
                    advice.push("A slow heart rate (under 50) can be normal for fit people and on beta blockers; tell your doctor if it comes with tiredness, dizziness or fainting.".to_string());
                    Level::Caution
                }
                EcgResult::HighHeartRate => {
                    advice.push("A fast heart rate (over 100–120 at rest) can follow caffeine, alcohol, dehydration, a fever or standing up (POTS). If it stays high at rest, or comes with chest pain or fainting, get it checked.".to_string());
                    Level::Caution
                }
                EcgResult::Inconclusive => {
                    advice.push("Inconclusive recordings are common: sit still with your arm resting on a table and try again.".to_string());
                    Level::Fine
                }
                EcgResult::Other => Level::Caution,
                EcgResult::Unknown => Level::Fine,
            };
            (format!("{}{hr}", ecg_name(r.ecg)), ecg_name(r.ecg).to_string(), level)
        }
        ReadingKind::Bowel => {
            let t = r.bristol.unwrap_or(4).clamp(1, 7);
            let (cat, level) = match t {
                1 => ("Constipation", Level::Avoid),
                2 => ("Constipation", Level::Caution),
                3 | 4 => ("Normal", Level::Fine),
                5 => ("Soft", Level::Fine),
                6 => ("Loose", Level::Caution),
                _ => ("Diarrhoea", Level::Avoid),
            };
            match t {
                1 | 2 => advice.push("Hard stools mean a slow transit. Fluids, fibre (built up slowly), kiwi, prunes and movement help; so may checking your medications and supplements for ones that slow the gut.".to_string()),
                6 | 7 => advice.push("Loose stools mean a fast transit. Look at sugar alcohols, lactose, coffee, alcohol and laxative medicines or supplements. See a doctor if it lasts more than a few days, or with blood, fever, or dehydration.".to_string()),
                _ => {}
            }
            (format!("Type {t} · {}", bristol_name(t)), cat.to_string(), level)
        }
    };
    if let Some(n) = orthostatic(r, others) {
        advice.push(n);
    }
    ReadingView { reading: r.clone(), title, category, level, advice }
}

/// The change from lying or sitting to standing, when a standing reading
/// follows one taken lying or sitting within 20 minutes.
pub fn orthostatic(r: &Reading, others: &[Reading]) -> Option<String> {
    if r.position != Position::Standing {
        return None;
    }
    let before = others
        .iter()
        .filter(|o| matches!(o.position, Position::Lying | Position::Sitting) && o.at_ms < r.at_ms && r.at_ms - o.at_ms <= 20 * 60_000)
        .max_by_key(|o| o.at_ms)?;
    let mut parts = Vec::new();
    if let (Some(a), Some(b)) = (before.heart_rate, r.heart_rate) {
        let rise = b as i64 - a as i64;
        if rise >= 30 {
            parts.push(format!(
                "Your heart rate rose by {rise} bpm on standing ({a} → {b}). A rise of 30 or more that lasts through 10 minutes of standing (40 for teenagers), without a fall in blood pressure, is one of the criteria for POTS: worth showing your doctor. It isn't a diagnosis on its own."
            ));
        } else if rise >= 1 {
            parts.push(format!("Your heart rate rose by {rise} bpm on standing ({a} → {b})."));
        }
    }
    if let (Some(s0), Some(d0), Some(s1), Some(d1)) = (before.systolic, before.diastolic, r.systolic, r.diastolic) {
        let ds = s0 as i64 - s1 as i64;
        let dd = d0 as i64 - d1 as i64;
        if ds >= 20 || dd >= 10 {
            parts.push(format!("Your blood pressure fell from {s0}/{d0} to {s1}/{d1} on standing. A fall of 20/10 or more within 3 minutes of standing is orthostatic hypotension: tell your doctor, especially if you feel dizzy."));
        }
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

/// A reading as events, for linking to meals and medications like a
/// symptom (with its id).
pub fn events(r: &Reading) -> Vec<SymptomLog> {
    let mut out = Vec::new();
    let mut ev = |id: &str, sev: u8| out.push(SymptomLog { id: r.id.clone(), at_ms: r.at_ms, symptom: id.to_string(), severity: sev, notes: String::new() });
    match r.kind {
        ReadingKind::BloodPressure => {
            if let (Some(s), Some(d)) = (r.systolic, r.diastolic) {
                match bp_class(s, d) {
                    Bp::Crisis => ev("bp_high", 9),
                    Bp::Stage2 => ev("bp_high", 7),
                    Bp::Stage1 => ev("bp_high", 5),
                    Bp::Low => ev("bp_low", 6),
                    _ => {}
                }
            }
            if r.position != Position::Standing && r.heart_rate.is_some_and(|h| h > 100) {
                ev("heart_fast", 5);
            }
        }
        ReadingKind::Ecg => match r.ecg {
            EcgResult::AFib => ev("ecg_irregular", 8),
            EcgResult::ExtraBeats => ev("ecg_irregular", 5),
            EcgResult::HighHeartRate => ev("heart_fast", 6),
            _ => {}
        },
        ReadingKind::Bowel => match r.bristol {
            Some(1) => ev("stool_hard", 7),
            Some(2) => ev("stool_hard", 5),
            Some(6) => ev("stool_loose", 5),
            Some(7) => ev("stool_loose", 7),
            _ => {}
        },
    }
    out
}

/// The event a reading stands for, if it's out of the ordinary (for its suspects).
pub fn main_event(r: &Reading) -> Option<SymptomLog> {
    events(r).into_iter().max_by_key(|e| e.severity)
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct VitalsSummary {
    /// "126/81 on average over 9 readings in the last 30 days", or empty.
    pub bp: String,
    pub bp_category: String,
    pub bp_level: Level,
    /// "12 ECGs: 10 sinus rhythm, 2 atrial fibrillation", or empty.
    pub ecg: String,
    /// What happened on standing up, lately.
    pub standing: Vec<String>,
    /// What meals and medications seem to do to your readings.
    pub effects: Vec<String>,
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

/// Blood pressure and heart over the last 30 days (90 for what affects them).
pub fn summary(readings: &[Reading], meals: &[MealComp], meds: &[MedDose], now_ms: i64) -> VitalsSummary {
    let day = 86_400_000i64;
    let recent: Vec<&Reading> = readings.iter().filter(|r| r.at_ms >= now_ms - 30 * day && r.at_ms <= now_ms + day).collect();
    let bps: Vec<(u32, u32)> = recent
        .iter()
        .filter(|r| r.kind == ReadingKind::BloodPressure && r.position != Position::Standing)
        .filter_map(|r| Some((r.systolic?, r.diastolic?)))
        .collect();
    let (bp, bp_category, bp_level) = if bps.is_empty() {
        (String::new(), String::new(), Level::Fine)
    } else {
        let s = mean(&bps.iter().map(|b| b.0 as f64).collect::<Vec<_>>()).round() as u32;
        let d = mean(&bps.iter().map(|b| b.1 as f64).collect::<Vec<_>>()).round() as u32;
        let v = view(&Reading { id: String::new(), at_ms: 0, kind: ReadingKind::BloodPressure, systolic: Some(s), diastolic: Some(d), heart_rate: None, position: Position::Unknown, ecg: EcgResult::Unknown, bristol: None, notes: String::new() }, &[]);
        let n = bps.len();
        (format!("{s}/{d} on average over {n} reading{} in the last 30 days (standing ones left out).", if n == 1 { "" } else { "s" }), v.category, v.level)
    };
    let ecgs: Vec<&&Reading> = recent.iter().filter(|r| r.kind == ReadingKind::Ecg && r.ecg != EcgResult::Unknown).collect();
    let ecg = if ecgs.is_empty() {
        String::new()
    } else {
        let mut counts: Vec<(EcgResult, usize)> = Vec::new();
        for r in &ecgs {
            match counts.iter_mut().find(|c| c.0 == r.ecg) {
                Some(c) => c.1 += 1,
                None => counts.push((r.ecg, 1)),
            }
        }
        counts.sort_by(|a, b| b.1.cmp(&a.1));
        let parts: Vec<String> = counts.iter().map(|(e, n)| format!("{n} {}", ecg_name(*e).to_lowercase())).collect();
        format!("{} ECG{} in the last 30 days: {}.", ecgs.len(), if ecgs.len() == 1 { "" } else { "s" }, parts.join(", "))
    };
    let all: Vec<Reading> = readings.to_vec();
    let mut standing: Vec<String> = recent.iter().rev().filter_map(|r| orthostatic(r, &all)).take(3).collect();
    standing.dedup();

    // What seems to move them: readings after an exposure against the rest.
    let h = 3_600_000i64;
    let since = now_ms - 90 * day;
    let bp_points: Vec<(i64, f64)> = readings
        .iter()
        .filter(|r| r.at_ms >= since && r.kind == ReadingKind::BloodPressure && r.position != Position::Standing)
        .filter_map(|r| Some((r.at_ms, r.systolic? as f64)))
        .collect();
    let hr_points: Vec<(i64, f64)> = readings
        .iter()
        .filter(|r| r.at_ms >= since && r.position != Position::Standing && r.kind != ReadingKind::Bowel)
        .filter_map(|r| Some((r.at_ms, r.heart_rate? as f64)))
        .collect();
    let meal_sum = |at: i64, from_h: i64, to_h: i64, t: T| -> f64 {
        meals.iter().filter(|m| m.meal.eaten_at_ms <= at - from_h * h && m.meal.eaten_at_ms >= at - to_h * h).map(|m| m.total.get(t)).sum()
    };
    struct Exposure<'a> {
        what: String,
        test: Box<dyn Fn(i64) -> bool + 'a>,
    }
    let mut exposures: Vec<Exposure> = vec![
        Exposure { what: "within 3 hours of caffeine (80 mg or more)".into(), test: Box::new(move |at| meal_sum(at, 0, 3, T::Caffeine) >= 80.0) },
        Exposure { what: "after a salty day (2,300 mg of sodium or more in the 24 hours before)".into(), test: Box::new(move |at| meal_sum(at, 0, 24, T::Sodium) >= 2300.0) },
        Exposure { what: "within 24 hours of alcohol (a drink or more)".into(), test: Box::new(move |at| meal_sum(at, 0, 24, T::Alcohol) >= 14.0) },
        Exposure { what: "within 2 hours of a large meal (800 kcal or more)".into(), test: Box::new(move |at| meal_sum(at, 0, 2, T::Kcal) >= 800.0) },
    ];
    let mut names: Vec<&str> = meds.iter().filter(|m| m.at_ms >= since).map(|m| m.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    for name in names {
        exposures.push(Exposure {
            what: format!("within 6 hours of {name}"),
            test: Box::new(move |at| meds.iter().any(|m| m.name == name && m.at_ms <= at && m.at_ms >= at - 6 * h)),
        });
    }
    let mut effects = Vec::new();
    for e in &exposures {
        for (points, label, unit, min_diff) in [(&bp_points, "systolic blood pressure", " mmHg", 4.0), (&hr_points, "heart rate", " bpm", 5.0)] {
            let (with, without): (Vec<&(i64, f64)>, Vec<&(i64, f64)>) = points.iter().partition(|p| (e.test)(p.0));
            if with.len() < 3 || without.len() < 3 {
                continue;
            }
            let a = mean(&with.iter().map(|p| p.1).collect::<Vec<_>>());
            let b = mean(&without.iter().map(|p| p.1).collect::<Vec<_>>());
            if (a - b).abs() >= min_diff {
                effects.push(format!(
                    "Your {label} averaged {a:.0}{unit} {}, against {b:.0}{unit} otherwise ({} and {} readings).",
                    e.what,
                    with.len(),
                    without.len()
                ));
            }
        }
    }
    VitalsSummary { bp, bp_category, bp_level, ecg, standing, effects }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bp(at: i64, s: u32, d: u32, hr: u32, p: Position) -> Reading {
        Reading { id: format!("r{at}"), at_ms: at, kind: ReadingKind::BloodPressure, systolic: Some(s), diastolic: Some(d), heart_rate: Some(hr), position: p, ecg: EcgResult::Unknown, bristol: None, notes: String::new() }
    }

    #[test]
    fn categories() {
        assert_eq!(view(&bp(0, 118, 76, 70, Position::Sitting), &[]).category, "Normal");
        assert_eq!(view(&bp(0, 125, 78, 70, Position::Sitting), &[]).category, "Elevated");
        assert_eq!(view(&bp(0, 128, 84, 70, Position::Sitting), &[]).category, "Stage 1 high");
        assert_eq!(view(&bp(0, 150, 85, 70, Position::Sitting), &[]).category, "Stage 2 high");
        assert_eq!(view(&bp(0, 185, 100, 70, Position::Sitting), &[]).level, Level::Avoid);
        assert_eq!(view(&bp(0, 86, 55, 70, Position::Sitting), &[]).category, "Low");
        assert_eq!(events(&bp(0, 150, 85, 70, Position::Sitting))[0].symptom, "bp_high");
    }

    #[test]
    fn standing_up() {
        let lying = bp(0, 112, 72, 64, Position::Lying);
        let standing = bp(10 * 60_000, 110, 75, 101, Position::Standing);
        let v = view(&standing, &[lying.clone(), standing.clone()]);
        assert!(v.advice.iter().any(|a| a.contains("rose by 37") && a.contains("POTS")), "{:?}", v.advice);
        let dropped = bp(3 * 60_000, 88, 60, 80, Position::Standing);
        let said = orthostatic(&dropped, &[lying]).unwrap();
        assert!(said.contains("orthostatic hypotension") && said.contains("from 112/72 to 88/60"), "{said}");
    }
}
