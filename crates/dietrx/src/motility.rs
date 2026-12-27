//! Gut motility: what in a meal speeds the gut up or slows it down.
//!
//! Most of it follows from triggers foods already carry; a few foods add an
//! effect of their own (the `motility` trigger: kiwi, prunes, senna). The
//! medications and supplements that move the gut are in `meds.rs`.
//!
//! Sources: coffee and the colon, Rao et al., Eur J Gastroenterol Hepatol
//! 1998 (a colonic response within minutes in about 3 in 10 people, decaf
//! too); sugar alcohols and excess fructose as osmotic laxatives, Monash
//! University and the FDA's sorbitol laxative labelling; fibre and transit,
//! the American College of Gastroenterology's 2021 IBS guideline; chilli,
//! Gonlachanvit et al., Aliment Pharmacol Ther 2003; ginger and stomach
//! emptying, Wu et al., Eur J Gastroenterol Hepatol 2008; fat and stomach
//! emptying (CCK), standard physiology; alcohol, Bode & Bode, Best Pract
//! Res Clin Gastroenterol 2003.

use crate::model::{Motility, MotilityNote};
use crate::triggers::{self, Comp, T};

/// One way a meal can move the gut.
pub struct Factor {
    pub id: &'static str,
    pub label: &'static str,
    pub direction: Motility,
    /// The triggers it is made of.
    pub ts: &'static [T],
    /// Below this, it doesn't count.
    pub min: f64,
    /// The amount that has half the effect it can have.
    pub half: f64,
    /// How strong it can be, 0–1.
    pub weight: f64,
    /// The hours after eating it shows up in.
    pub min_h: f64,
    pub max_h: f64,
    pub why: &'static str,
}

use Motility::*;
use T::*;

pub const FACTORS: &[Factor] = &[
    Factor { id: "coffee", label: "coffee", direction: Speeds, ts: &[Coffee], min: 0.3, half: 0.7, weight: 0.8, min_h: 0.0, max_h: 6.0,
        why: "Coffee, decaf too, sets the colon moving within minutes in about 3 in 10 people." },
    Factor { id: "polyols", label: "sugar alcohols", direction: Speeds, ts: &[Sorbitol, Mannitol, Polyol], min: 1.5, half: 5.0, weight: 1.0, min_h: 0.5, max_h: 12.0,
        why: "Sugar alcohols (sorbitol, mannitol, xylitol…) draw water into the bowel: around 10 g loosens stools in many people." },
    Factor { id: "fructose", label: "excess fructose", direction: Speeds, ts: &[Fructose], min: 2.0, half: 6.0, weight: 0.7, min_h: 0.5, max_h: 12.0,
        why: "Fructose beyond the glucose that carries it is poorly absorbed and draws water into the bowel." },
    Factor { id: "lactose", label: "lactose", direction: Speeds, ts: &[Lactose], min: 5.0, half: 12.0, weight: 0.6, min_h: 0.5, max_h: 12.0,
        why: "In people who don't digest lactose, it draws water into the bowel and ferments: loose stools and gas." },
    Factor { id: "fibre", label: "fibre", direction: Speeds, ts: &[Fiber], min: 4.0, half: 8.0, weight: 0.6, min_h: 12.0, max_h: 72.0,
        why: "Fibre adds bulk and holds water, speeding things along over a day or two (psyllium also firms loose stools)." },
    Factor { id: "capsaicin", label: "chilli heat", direction: Speeds, ts: &[Capsaicin], min: 0.4, half: 1.0, weight: 0.6, min_h: 2.0, max_h: 24.0,
        why: "Chilli speeds food through the gut and can bring on urgency and burning." },
    Factor { id: "alcohol", label: "alcohol", direction: Speeds, ts: &[Alcohol], min: 10.0, half: 28.0, weight: 0.6, min_h: 4.0, max_h: 24.0,
        why: "Alcohol hurries the bowel and cuts how much water it takes back: loose stools the morning after." },
    Factor { id: "ginger", label: "ginger", direction: Speeds, ts: &[Ginger], min: 0.5, half: 1.0, weight: 0.4, min_h: 0.0, max_h: 6.0,
        why: "Ginger speeds stomach emptying (a gentle prokinetic) and eases nausea." },
    Factor { id: "food", label: "", direction: Speeds, ts: &[Motility], min: 0.2, half: 0.6, weight: 0.8, min_h: 4.0, max_h: 48.0,
        why: "Known to ease constipation, beyond what their fibre and sugars explain." },
    Factor { id: "fat", label: "fat", direction: Slows, ts: &[Fat], min: 20.0, half: 30.0, weight: 0.6, min_h: 0.0, max_h: 12.0,
        why: "Fat slows stomach emptying, so a fatty meal sits longer (in IBS it can also hurry the colon)." },
];

pub fn by_id(id: &str) -> Option<&'static Factor> {
    FACTORS.iter().find(|f| f.id == id)
}

impl Factor {
    pub fn amount(&self, c: &Comp) -> f64 {
        let v: f64 = self.ts.iter().map(|t| c.get(*t)).sum();
        if self.id == "food" {
            v.abs()
        } else {
            v
        }
    }

    /// 0–1: how strongly a meal with this composition has it.
    pub fn strength(&self, c: &Comp) -> f64 {
        let v = self.amount(c);
        if v < self.min {
            return 0.0;
        }
        self.weight * (1.0 - 0.5f64.powf(v / self.half))
    }

    pub fn direction_of(&self, c: &Comp) -> Motility {
        if self.id == "food" && c.get(T::Motility) < 0.0 {
            Slows
        } else {
            self.direction
        }
    }
}

/// What in a meal speeds the gut or slows it, strongest first.
pub fn meal_notes(total: &Comp, parts: &[(String, Comp)]) -> Vec<MotilityNote> {
    let mut out = Vec::new();
    for f in FACTORS {
        let strength = f.strength(total);
        if strength < 0.15 {
            continue;
        }
        let mut from: Vec<(&str, f64)> = parts.iter().map(|(n, c)| (n.as_str(), f.amount(c))).filter(|(_, v)| *v > 1e-9).collect();
        from.sort_by(|a, b| b.1.total_cmp(&a.1));
        let unit_t = f.ts[0];
        let detail = from
            .iter()
            .take(3)
            .map(|(n, v)| {
                let a = triggers::amount_text(unit_t, *v);
                if a.is_empty() {
                    n.to_string()
                } else {
                    format!("{n} ({a})")
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        let label = if f.id == "food" {
            from.iter().take(3).map(|(n, _)| *n).collect::<Vec<_>>().join(", ")
        } else {
            f.label.to_string()
        };
        out.push(MotilityNote { direction: f.direction_of(total), label, detail, why: f.why.to_string(), strength });
    }
    out.sort_by(|a, b| b.strength.total_cmp(&a.strength));
    out
}

// ------------------------------------------------------------------ your gut

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MotilityEffect {
    /// "coffee", "kiwi", "Magnesium citrate".
    pub subject: String,
    pub medication: bool,
    /// Which way it seems to move you.
    pub direction: Motility,
    /// Its usual effect, when one is known.
    pub expected: Option<Motility>,
    /// Average Bristol type after it, and otherwise.
    pub with_avg: f64,
    pub without_avg: f64,
    pub with_n: u32,
    pub without_n: u32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MotilityKnown {
    pub name: String,
    pub medication: bool,
    pub direction: Motility,
    pub why: String,
    /// Times in the last 7 days (0 for a routine medication not logged).
    pub times: u32,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MotilityReport {
    /// How your bowel movements have been, lately.
    pub summary: Vec<String>,
    /// What seems to speed you up or slow you down, from your own logs.
    pub effects: Vec<MotilityEffect>,
    /// What you've had lately that's known to move the gut.
    pub known: Vec<MotilityKnown>,
}

/// A point on the Bristol scale at a time: a bowel movement, or constipation
/// (counted as 1.5) or diarrhoea (6.5) logged as a symptom.
pub struct Outcome {
    pub at_ms: i64,
    pub bristol: f64,
}

pub fn report(
    outcomes: &[Outcome],
    meals: &[crate::symptoms::MealComp],
    meds: &[crate::symptoms::MedDose],
    my_meds: &[String],
    now_ms: i64,
) -> MotilityReport {
    let day = 86_400_000i64;
    let h = 3_600_000.0;
    let mut summary = Vec::new();
    let month: Vec<&Outcome> = outcomes.iter().filter(|o| o.at_ms >= now_ms - 30 * day && o.at_ms <= now_ms + day).collect();
    if !month.is_empty() {
        let hard = month.iter().filter(|o| o.bristol < 2.6).count();
        let loose = month.iter().filter(|o| o.bristol > 5.4).count();
        let normal = month.len() - hard - loose;
        let first = month.iter().map(|o| o.at_ms).min().unwrap_or(now_ms);
        let days = ((now_ms - first) as f64 / day as f64).max(1.0);
        summary.push(format!(
            "{} logged in the last 30 days{}: {hard} hard or constipated, {normal} normal, {loose} loose.",
            if month.len() == 1 { "1 bowel movement or gut symptom".to_string() } else { format!("{} bowel movements and gut symptoms", month.len()) },
            // A rate needs more than a day or so to mean anything.
            if days >= 2.0 { format!(" (about {:.1} a day over {days:.0} days)", month.len() as f64 / days) } else { String::new() },
        ));
        let avg = month.iter().map(|o| o.bristol).sum::<f64>() / month.len() as f64;
        summary.push(format!(
            "Average Bristol type {avg:.1}: {}",
            if avg < 2.8 {
                "on the slow side."
            } else if avg > 5.2 {
                "on the fast side."
            } else {
                "within the usual range (3–5)."
            }
        ));
    }

    // Exposures: each factor (and each food with its own effect), each medication.
    struct Subject {
        name: String,
        medication: bool,
        expected: Option<Motility>,
        times: Vec<i64>,
        min_h: f64,
        max_h: f64,
    }
    let mut subjects: Vec<Subject> = Vec::new();
    for f in FACTORS {
        if f.id == "food" {
            continue;
        }
        let times: Vec<i64> = meals.iter().filter(|m| f.strength(&m.total) >= 0.2).map(|m| m.meal.eaten_at_ms).collect();
        subjects.push(Subject { name: f.label.into(), medication: false, expected: Some(f.direction), times, min_h: f.min_h, max_h: f.max_h });
    }
    let food = by_id("food").expect("listed");
    let mut foods: Vec<String> = meals.iter().flat_map(|m| m.parts.iter().filter(|p| p.1.get(T::Motility).abs() > 0.1).map(|p| p.0.clone())).collect();
    foods.sort();
    foods.dedup();
    for name in foods {
        let times: Vec<i64> = meals.iter().filter(|m| m.parts.iter().any(|p| p.0 == name)).map(|m| m.meal.eaten_at_ms).collect();
        let sign: f64 = meals.iter().flat_map(|m| m.parts.iter()).filter(|p| p.0 == name).map(|p| p.1.get(T::Motility)).sum();
        let expected = Some(if sign < 0.0 { Slows } else { Speeds });
        subjects.push(Subject { name, medication: false, expected, times, min_h: food.min_h, max_h: food.max_h });
    }
    let mut names: Vec<&str> = meds.iter().map(|m| m.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    for name in names {
        let doses: Vec<&crate::symptoms::MedDose> = meds.iter().filter(|m| m.name == name).collect();
        let m = doses[0].motility();
        let expected = if m >= 0.4 {
            Some(Speeds)
        } else if m <= -0.4 {
            Some(Slows)
        } else {
            None
        };
        subjects.push(Subject { name: name.to_string(), medication: true, expected, times: doses.iter().map(|d| d.at_ms).collect(), min_h: 0.0, max_h: 48.0 });
    }

    let mut effects = Vec::new();
    for s in &subjects {
        if s.times.len() < 2 {
            continue;
        }
        let (start, end) = (s.times.iter().min().copied().unwrap_or(0) - 7 * day, now_ms + day);
        let mut with = Vec::new();
        let mut without = Vec::new();
        for o in outcomes.iter().filter(|o| o.at_ms >= start && o.at_ms <= end) {
            let after = s.times.iter().any(|&t| {
                let dt = (o.at_ms - t) as f64 / h;
                dt >= s.min_h && dt <= s.max_h
            });
            if after {
                with.push(o.bristol);
            } else {
                without.push(o.bristol);
            }
        }
        if with.len() < 3 || without.len() < 3 {
            continue;
        }
        let a = with.iter().sum::<f64>() / with.len() as f64;
        let b = without.iter().sum::<f64>() / without.len() as f64;
        if (a - b).abs() < 0.6 {
            continue;
        }
        let direction = if a > b { Speeds } else { Slows };
        let usual = match s.expected {
            Some(e) if e == direction => format!(" {} usually {} too.", cap(&s.name), if e == Speeds { "speeds things up" } else { "slows things down" }),
            Some(_) => " That's the opposite of its usual effect, so something else may be at work.".to_string(),
            None => String::new(),
        };
        let lag = if s.max_h <= 12.0 { format!("Within {:.0} hours of", s.max_h) } else { format!("In the {:.0} hours after", s.max_h) };
        effects.push(MotilityEffect {
            subject: s.name.clone(),
            medication: s.medication,
            direction,
            expected: s.expected,
            with_avg: a,
            without_avg: b,
            with_n: with.len() as u32,
            without_n: without.len() as u32,
            text: format!(
                "{lag} {}, your stools averaged type {a:.1}, against {b:.1} otherwise ({} and {} logged): {}.{usual}",
                s.name,
                with.len(),
                without.len(),
                if direction == Speeds { "looser and faster" } else { "harder and slower" }
            ),
        });
    }
    effects.sort_by(|x, y| ((y.with_avg - y.without_avg).abs() * (y.with_n as f64).sqrt()).total_cmp(&((x.with_avg - x.without_avg).abs() * (x.with_n as f64).sqrt())));
    effects.truncate(12);

    // What you've had in the last week that's known to move the gut.
    let week = now_ms - 7 * day;
    let mut known: Vec<MotilityKnown> = Vec::new();
    let mut med_names: Vec<String> = meds.iter().filter(|m| m.at_ms >= week).map(|m| m.name.clone()).collect();
    for n in my_meds {
        med_names.push(n.clone());
    }
    med_names.sort_by_key(|n| n.to_lowercase());
    med_names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    for name in med_names {
        let Some(drug) = crate::meds::lookup(&name) else { continue };
        let m = drug.motility();
        if m.abs() < 0.4 {
            continue;
        }
        let c = drug.class();
        let times = meds.iter().filter(|d| d.at_ms >= week && d.name.eq_ignore_ascii_case(&name)).count() as u32;
        let why = if c.motility_why.is_empty() { crate::meds::motility_word(m).to_string() } else { c.motility_why.to_string() };
        known.push(MotilityKnown { name, medication: true, direction: if m > 0.0 { Speeds } else { Slows }, why, times });
    }
    for f in FACTORS {
        let hits: Vec<&crate::symptoms::MealComp> = meals.iter().filter(|m| m.meal.eaten_at_ms >= week && f.strength(&m.total) >= 0.25).collect();
        if hits.is_empty() {
            continue;
        }
        let name = if f.id == "food" {
            let mut n: Vec<String> = hits.iter().flat_map(|m| m.parts.iter().filter(|p| p.1.get(T::Motility).abs() > 0.1).map(|p| p.0.clone())).collect();
            n.sort();
            n.dedup();
            n.join(", ")
        } else {
            f.label.to_string()
        };
        known.push(MotilityKnown { name, medication: false, direction: f.direction, why: f.why.to_string(), times: hits.len() as u32 });
    }
    known.sort_by(|a, b| b.medication.cmp(&a.medication).then(b.times.cmp(&a.times)));
    MotilityReport { summary, effects, known }
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use crate::analyze::analyze_text;

    #[test]
    fn coffee_and_prunes_speed_a_fry_up_slows() {
        let a = analyze_text("a cup of coffee and 6 prunes", &[]);
        assert!(a.motility.iter().any(|m| m.label == "coffee"), "{:?}", a.motility);
        assert!(a.motility.iter().any(|m| m.label == "sugar alcohols" && m.detail.contains("prunes")), "{:?}", a.motility);
        let b = analyze_text("bacon, 2 fried eggs, sausage and buttered toast", &[]);
        assert!(b.motility.iter().any(|m| m.label == "fat" && m.direction == crate::model::Motility::Slows), "{:?}", b.motility);
        let c = analyze_text("2 kiwis", &[]);
        assert!(c.motility.iter().any(|m| m.label.contains("kiwi")), "{:?}", c.motility);
    }
}
