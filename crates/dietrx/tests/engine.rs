//! The engine end to end: logging, persistence, suspects, patterns,
//! import and export.

use dietrx::*;

const H: i64 = 3_600_000;
const DAY: i64 = 24 * H;
const T0: i64 = 1_800_000_000_000;

fn engine() -> (std::sync::Arc<Engine>, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let e = Engine::new(dir.path().to_string_lossy().into()).unwrap();
    (e, dir)
}

fn choose(e: &Engine, ids: &[&str]) {
    let mut s = e.settings();
    s.conditions = ids.iter().map(|id| ChosenCondition { id: id.to_string(), strictness: Strictness::Standard }).collect();
    e.set_settings(s).unwrap();
}

fn meal(e: &Engine, at: i64, text: &str) -> String {
    e.log_meal(MealInput { eaten_at_ms: at, kind: MealKind::Lunch, name: String::new(), text: text.into(), label: None, notes: String::new() }).unwrap()
}

fn symptom(e: &Engine, at: i64, id: &str, severity: u8) -> String {
    e.log_symptom(SymptomInput { at_ms: at, symptom: id.into(), severity, notes: String::new() }).unwrap()
}

#[test]
fn meals_are_kept_and_scored() {
    let (e, dir) = engine();
    choose(&e, &["gluten_free", "low_fodmap"]);
    let id = meal(&e, T0, "whole wheat toast with butter");
    let list = e.meals_between(T0 - DAY, T0 + DAY);
    assert_eq!(list.len(), 1);
    assert!(list[0].overall >= 9);
    assert_eq!(list[0].flagged[0].id, "gluten_free");
    // It survives a restart.
    drop(e);
    let e = Engine::new(dir.path().to_string_lossy().into()).unwrap();
    assert_eq!(e.meal(id.clone()).unwrap().text, "whole wheat toast with butter");
    assert_eq!(e.settings().conditions.len(), 2);
    e.delete_meal(id).unwrap();
    assert!(e.meals_between(0, i64::MAX).is_empty());
}

#[test]
fn a_headache_points_at_the_pho() {
    let (e, _d) = engine();
    choose(&e, &["headache"]);
    meal(&e, T0, "oatmeal with blueberries");
    let pho = meal(&e, T0 + 4 * H, "pho");
    meal(&e, T0 + 8 * H, "an apple");
    let s = symptom(&e, T0 + 10 * H, "headache", 7);
    let sus = e.suspects(s);
    assert!(!sus.is_empty());
    assert_eq!(sus[0].meal_id, pho);
    assert!(sus[0].triggers.iter().any(|t| t.contains("glutamate") || t.contains("histamine")), "{:?}", sus[0].triggers);
}

#[test]
fn caffeine_withdrawal_is_a_suspect() {
    let (e, _d) = engine();
    for d in 1..9 {
        meal(&e, T0 - d * DAY, "2 cups of coffee");
    }
    let s = symptom(&e, T0 + 12 * H, "headache", 6);
    let sus = e.suspects(s);
    assert!(sus.iter().any(|s| s.meal_name == "Caffeine withdrawal"), "{sus:?}");
    assert!(e.caffeine_note(T0 + DAY).is_some());
}

#[test]
fn patterns_emerge() {
    let (e, _d) = engine();
    for d in 0..10 {
        let t = T0 + d * DAY;
        meal(&e, t, "oatmeal with strawberries");
        if d % 2 == 0 {
            meal(&e, t + 5 * H, "salami and aged cheddar with a glass of red wine");
            symptom(&e, t + 9 * H, "headache", 6);
        } else {
            meal(&e, t + 5 * H, "chicken with rice and green beans");
            symptom(&e, t + 9 * H, "headache", 0);
        }
    }
    let p = e.patterns();
    assert!(!p.is_empty());
    assert!(p.iter().any(|p| p.symptom == "headache" && (p.subject.contains("tyramine") || p.subject.contains("histamine") || p.subject == "red wine")), "{p:?}");
}

#[test]
fn export_and_import() {
    let (e, _d) = engine();
    choose(&e, &["sibo"]);
    meal(&e, T0, "pizza");
    symptom(&e, T0 + H, "bloating", 5);
    let json = e.export_json(T0).unwrap();
    let (f, _d2) = engine();
    let r = f.import_json(json.clone(), false).unwrap();
    assert_eq!((r.meals, r.symptoms), (1, 1));
    assert_eq!(f.settings().conditions.len(), 1);
    // Merging again adds nothing.
    let r = f.import_json(json, false).unwrap();
    assert_eq!((r.meals, r.symptoms), (0, 0));
    assert!(f.import_json("{\"app\":\"Other\"}".into(), true).is_err());
}

#[test]
fn guides_and_catalogs() {
    for c in condition_catalog() {
        let g = condition_guide(c.id.clone()).unwrap();
        assert!(!g.avoid.is_empty() || !g.caution.is_empty(), "{} has nothing to avoid", c.id);
    }
    let g = condition_guide("headache".into()).unwrap();
    assert!(g.hidden.iter().any(|h| h.name == "yeast extract"));
    let g = condition_guide("gluten_free".into()).unwrap();
    assert!(g.hidden.iter().any(|h| h.name == "malt"));
    assert!(symptom_catalog().len() > 10);
    assert_eq!(export_file_name("backup".into(), 1_764_340_000_000, 0), "dietrx-backup-2025-11-28-1426.json");
}

#[test]
fn recent_meals_count_repeats() {
    let (e, _d) = engine();
    meal(&e, T0, "coffee");
    meal(&e, T0 + DAY, "coffee");
    meal(&e, T0 + DAY + H, "bagel");
    let r = e.recent_meals(5);
    assert_eq!(r[0].text, "coffee");
    assert_eq!(r[0].times, 2);
}
