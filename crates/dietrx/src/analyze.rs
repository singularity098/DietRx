//! From what someone ate to a score per condition: the meal's words become
//! foods and amounts, the foods' triggers add up, and each condition's rules
//! (`conditions.rs`) turn the totals into points with reasons.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;

use crate::conditions::{self, Condition};
use crate::kb::{self, Kb, Tok};
use crate::model::*;
use crate::triggers::{self, Comp, N, T};

/// A food in a meal and how much of it.
#[derive(Debug, Clone, Default)]
pub struct Item {
    /// None: the part of a label's nutrition panel no ingredient explains.
    pub food: Option<usize>,
    pub grams: f64,
    pub phrase: String,
    pub amount: String,
    /// The amount was said ("8 oz", "3 eggs"), not a serving taken for granted.
    pub measured: bool,
    /// On a label, inside a matched ingredient's brackets or in its
    /// "Contains:" line: it counts for presence, not amount.
    pub presence_only: bool,
    /// What it was said to be made without ("gluten free pizza").
    pub free: Vec<&'static FreeOf>,
}

/// "Gluten free", "vegan": what a food made that way doesn't have.
#[derive(Debug, PartialEq)]
pub struct FreeOf {
    /// As written before a food's name; its first word is what's matched.
    pub text: &'static str,
    pub without: &'static [T],
}

const FREE_OF: &[FreeOf] = &[
    FreeOf { text: "gluten free", without: &[T::Gluten] },
    FreeOf { text: "wheat free", without: &[T::Gluten] },
    FreeOf { text: "dairy free", without: &[T::Dairy, T::Lactose] },
    FreeOf { text: "milk free", without: &[T::Dairy, T::Lactose] },
    FreeOf { text: "lactose free", without: &[T::Lactose] },
    FreeOf { text: "egg free", without: &[T::Egg] },
    FreeOf { text: "soy free", without: &[T::Soy] },
    FreeOf { text: "nut free", without: &[T::Treenut, T::Peanut] },
    FreeOf { text: "peanut free", without: &[T::Peanut] },
    FreeOf { text: "sugar free", without: &[T::Added] },
    FreeOf { text: "fat free", without: &[T::Fat] },
    FreeOf { text: "caffeine free", without: &[T::Caffeine] },
    FreeOf { text: "alcohol free", without: &[T::Alcohol] },
    FreeOf { text: "msg free", without: &[T::GluAdded] },
    FreeOf { text: "meat free", without: &[T::Meat, T::Slaughter] },
    FreeOf {
        text: "vegan",
        without: &[
            T::Meat, T::Slaughter, T::Fish, T::Shellfish, T::Dairy, T::Lactose, T::Egg, T::Honey, T::Animal, T::MaybeAnimal,
        ],
    },
];

fn free_of(first_word: &str) -> Option<&'static FreeOf> {
    FREE_OF.iter().find(|f| f.text.split(' ').next() == Some(first_word))
}

/// "Gluten free", "non-dairy", "plant-based", "vegan" at word `i`: what it
/// rules out, and how many words it took.
fn free_at(toks: &[Tok], i: usize) -> Option<(&'static FreeOf, usize)> {
    let word = |k: usize| toks.get(k).and_then(Tok::word);
    match (word(i)?, word(i + 1)) {
        ("vegan", _) => free_of("vegan").map(|f| (f, 1)),
        ("plant", Some("based")) => free_of("vegan").map(|f| (f, 2)),
        ("decaf" | "decaffeinated", Some(_)) => free_of("caffeine").map(|f| (f, 1)),
        ("nonalcoholic", _) => free_of("alcohol").map(|f| (f, 1)),
        ("non" | "zero", Some("alcoholic" | "alcohol")) => free_of("alcohol").map(|f| (f, 2)),
        ("nondairy", _) => free_of("dairy").map(|f| (f, 1)),
        ("non", Some("dairy")) => free_of("dairy").map(|f| (f, 2)),
        // "Eggs, free range" are eggs.
        (w, Some("free")) if word(i + 2) != Some("range") => free_of(w).map(|f| (f, 2)),
        _ => None,
    }
}

/// Takes out what a food was said to be made without.
fn take_out(c: &mut Comp, free: &[&FreeOf]) {
    for &t in free.iter().flat_map(|f| f.without) {
        let had = c.get(t);
        let mut less = |t: T, by: f64| c.set(t, (c.get(t) - by).max(0.0));
        match t {
            T::Added => {
                less(T::Sugar, had);
                less(T::Carbs, had);
                less(T::Kcal, had * 4.0);
                let sugar = c.get(T::Sugar);
                c.set(T::Sucrose, c.get(T::Sucrose).min(sugar));
            }
            T::Fat => less(T::Kcal, had * 9.0),
            _ => {}
        }
        c.set(t, 0.0);
    }
}

// ------------------------------------------------------------------ meal text

fn number_word(w: &str) -> Option<f64> {
    Some(match w {
        "one" | "single" => 1.0,
        "two" | "couple" | "double" => 2.0,
        "three" | "triple" | "few" | "several" => 3.0,
        "four" => 4.0,
        "five" => 5.0,
        "six" => 6.0,
        "seven" => 7.0,
        "eight" => 8.0,
        "nine" => 9.0,
        "ten" => 10.0,
        "eleven" => 11.0,
        "twelve" | "dozen" => 12.0,
        "half" => 0.5,
        "quarter" => 0.25,
        "third" => 1.0 / 3.0,
        _ => return None,
    })
}

fn numeral(w: &str) -> Option<f64> {
    if let Some((a, b)) = w.split_once('/') {
        let a: f64 = a.parse().ok()?;
        let b: f64 = b.parse().ok()?;
        return (b > 0.0).then(|| a / b);
    }
    w.parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0 && *v < 100_000.0)
}

fn size_word(w: &str) -> Option<f64> {
    Some(match w {
        "small" => 0.7,
        "little" => 0.4,
        "tiny" | "bit" => 0.3,
        "touch" => 0.2,
        "hint" | "smidge" | "smidgen" => 0.15,
        "mini" => 0.5,
        "medium" | "regular" | "normal" => 1.0,
        "large" | "big" => 1.4,
        "generous" | "extra" => 1.5,
        "heaping" | "heaped" => 1.3,
        "huge" | "jumbo" | "giant" | "lot" | "massive" => 2.0,
        _ => return None,
    })
}

/// Generic sizes, in grams; None for counted things (a slice, a piece),
/// which are a food's own serving unless the food says otherwise.
fn generic_unit(w: &str) -> Option<(&'static str, Option<f64>)> {
    Some(match w {
        "g" | "gram" | "gm" | "gms" | "gr" | "grm" => ("g", Some(1.0)),
        "kg" | "kgs" | "kilo" | "kilogram" => ("kg", Some(1000.0)),
        "mg" | "milligram" => ("mg", Some(0.001)),
        "oz" | "ounce" | "ozs" => ("oz", Some(28.35)),
        "floz" => ("fl oz", Some(29.6)),
        "lb" | "pound" | "lbs" => ("lb", Some(453.6)),
        "ml" | "milliliter" | "millilitre" | "mls" | "cc" => ("ml", Some(1.0)),
        "cl" => ("cl", Some(10.0)),
        "dl" => ("dl", Some(100.0)),
        "l" | "liter" | "litre" => ("litre", Some(1000.0)),
        "cup" | "cupful" => ("cup", Some(240.0)),
        "tbsp" | "tablespoon" | "tbs" | "tbl" | "tblsp" => ("tbsp", Some(15.0)),
        "tsp" | "teaspoon" => ("tsp", Some(5.0)),
        "spoon" | "spoonful" => ("spoonful", Some(15.0)),
        "glass" => ("glass", Some(250.0)),
        "mug" => ("mug", Some(350.0)),
        "can" | "tin" => ("can", Some(355.0)),
        "bottle" => ("bottle", Some(500.0)),
        "pint" | "pt" => ("pint", Some(473.0)),
        "quart" | "qt" => ("quart", Some(946.0)),
        "gallon" | "gal" => ("gallon", Some(3785.0)),
        "shot" => ("shot", Some(44.0)),
        "bowl" => ("bowl", Some(350.0)),
        "plate" | "plateful" => ("plate", Some(400.0)),
        "handful" => ("handful", Some(30.0)),
        "scoop" => ("scoop", Some(30.0)),
        "pinch" => ("pinch", Some(0.4)),
        "dash" => ("dash", Some(0.6)),
        "splash" => ("splash", Some(30.0)),
        "drizzle" => ("drizzle", Some(7.0)),
        "sprinkle" => ("sprinkle", Some(2.0)),
        "knob" => ("knob", Some(10.0)),
        "dollop" => ("dollop", Some(30.0)),
        "square" => ("square", Some(10.0)),
        "bite" => ("bite", Some(15.0)),
        "sip" => ("sip", Some(20.0)),
        "mouthful" => ("mouthful", Some(20.0)),
        "carton" => ("carton", Some(250.0)),
        "bag" => ("bag", Some(40.0)),
        "slice" => ("slice", None),
        "piece" | "pc" | "pcs" => ("piece", None),
        "serving" | "portion" | "helping" | "serve" => ("serving", None),
        "clove" => ("clove", None),
        "strip" | "rasher" => ("strip", None),
        "link" => ("link", None),
        "patty" => ("patty", None),
        "fillet" | "filet" => ("fillet", None),
        "stick" => ("stick", None),
        "bar" => ("bar", None),
        "sheet" => ("sheet", None),
        "wedge" => ("wedge", None),
        "spear" => ("spear", None),
        "stalk" => ("stalk", None),
        "ear" => ("ear", None),
        "head" => ("head", None),
        "packet" | "pack" | "sachet" => ("pack", None),
        "container" | "pot" | "tub" => ("container", None),
        _ => return None,
    })
}

const STOP: &[&str] = &[
    "a", "an", "the", "of", "some", "my", "i", "had", "ate", "have", "having", "eat", "eaten", "eating", "drank", "drink", "drinking",
    "for", "breakfast", "lunch", "dinner", "supper", "brunch", "snack", "about", "around", "approx", "approximately", "roughly",
    "just", "also", "on", "in", "at", "to", "top", "side", "today", "this", "morning", "tonight", "yesterday", "homemade", "from",
    "tender", "restaurant", "takeout", "takeaway", "am", "pm", "was", "were", "is", "are", "it", "that", "very", "really", "amount", "some",
    "few", "bunch", "lot", "lots", "like", "maybe", "probably", "with", "and", "plus", "then", "or", "w", "x", "each", "every",
    "plain", "fresh", "cooked", "raw", "hot", "cold", "warm", "iced", "grilled", "fried", "baked", "roasted", "steamed", "boiled",
    "organic", "bowlful", "cupful", "store", "bought", "went", "out", "got", "per", "we", "me", "us", "after", "before", "later",
    "quick", "late", "early", "night", "noon", "evening", "afternoon", "meal", "dish", "food", "piece", "thing", "stuff", "sliced",
    "chopped", "diced", "mixed", "topped", "covered", "dipped", "filled", "stuffed", "spread", "sauteed", "lightly", "heavily",
    "only", "both", "not", "any", "less", "lean", "eg", "ie", "more", "added", "low", "fat", "free", "reduced", "light", "lite", "diet",
    // Joining words in Spanish, French, Italian and German dish names ("huevos con chorizo", "poulet et frites"): names that
    // need them ("pico de gallo", "tacos al pastor") are matched whole before these are skipped.
    "de", "del", "la", "el", "los", "las", "en", "al", "et", "und", "le", "les", "du", "des", "au", "aux", "di", "alla", "alle",
];

/// Words after which a food wasn't eaten: "burger without cheese".
const WITHOUT: &[&str] = &["no", "without", "sans", "minus", "sin", "senza", "ohne"];

/// Units that are an exact measure: "a large 16 oz coffee" is 16 oz.
const EXACT: &[&str] = &["g", "kg", "mg", "oz", "fl oz", "lb", "ml", "cl", "dl", "litre"];

/// "with" in the languages dish names are often written in: "huevos con chorizo", "steak avec frites".
const WITH: &[&str] = &["with", "w", "con", "avec", "mit"];

fn is_stop(w: &str) -> bool {
    STOP.iter().any(|s| kb::singular(s) == w)
}

/// "2.50" → "2.5", "2.0" → "2".
fn trim_zeros(s: &str) -> &str {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
    }
}

fn fmt_qty(q: f64) -> String {
    let whole = q.trunc();
    let frac = q - whole;
    let f = if (frac - 0.5).abs() < 0.02 {
        "½"
    } else if (frac - 0.25).abs() < 0.02 {
        "¼"
    } else if (frac - 0.75).abs() < 0.02 {
        "¾"
    } else if (frac - 1.0 / 3.0).abs() < 0.02 {
        "⅓"
    } else if (frac - 2.0 / 3.0).abs() < 0.02 {
        "⅔"
    } else if let Some(e) = [(0.125, "⅛"), (0.375, "⅜"), (0.625, "⅝"), (0.875, "⅞")].iter().find(|e| (frac - e.0).abs() < 0.002) {
        e.1
    } else if frac < 0.02 {
        ""
    } else {
        // "0.1" wouldn't do for an eighth of a cup.
        let text = if q < 1.0 { format!("{q:.2}") } else { format!("{q:.1}") };
        return trim_zeros(&text).to_string();
    };
    if whole == 0.0 && !f.is_empty() {
        f.to_string()
    } else {
        format!("{}{}", whole as i64, f)
    }
}

fn plural(unit: &str, q: f64) -> String {
    if q <= 1.0 + 1e-9 || ["shrimp", "asparagus", "g", "kg", "mg", "oz", "fl oz", "lb", "ml", "cl", "dl", "tbsp", "tsp"].contains(&unit) {
        return unit.to_string();
    }
    let consonant_y = unit.ends_with('y') && !unit.ends_with(|c| "aeiou".contains(c)) && !["ay", "ey", "oy", "uy"].iter().any(|e| unit.ends_with(e));
    if consonant_y {
        format!("{}ies", &unit[..unit.len() - 1])
    } else if matches!(unit, "potato" | "tomato") || unit.ends_with("ch") || unit.ends_with("sh") || unit.ends_with('s') || unit.ends_with('x') {
        format!("{unit}es")
    } else {
        format!("{unit}s")
    }
}

pub fn grams_text(g: f64) -> String {
    if g >= 1000.0 {
        format!("{:.1} kg", g / 1000.0).replace(".0 ", " ")
    } else if g >= 10.0 {
        format!("{:.0} g", g)
    } else if g >= 1.0 {
        format!("{:.1} g", g).replace(".0 ", " ")
    } else {
        format!("{} g", trim_zeros(&format!("{g:.2}")))
    }
}

/// How the next number joins the one before it.
#[derive(Default, Clone, Copy, PartialEq)]
enum Join {
    /// "2 8 oz steaks", "two dozen": times.
    #[default]
    Times,
    /// "one and a half": plus.
    Plus,
    /// "2 to 3", "2 or 3", "2-3": the middle.
    Range,
}

#[derive(Default)]
struct Pending {
    qty: Option<f64>,
    last_was_number: bool,
    join: Join,
    size: f64,
    unit: Option<(String, Option<f64>)>,
    /// The number is of what the next food is an ingredient of ("2 turkey sandwiches").
    kind: bool,
}

impl Pending {
    fn new() -> Self {
        Pending { size: 1.0, ..Default::default() }
    }
    fn is_set(&self) -> bool {
        self.qty.is_some() || self.unit.is_some() || (self.size - 1.0).abs() > 1e-9
    }
    fn number(&mut self, n: f64, fraction: bool) {
        self.qty = Some(match self.qty {
            None => n,
            Some(q) => match self.join {
                Join::Range => (q + n) / 2.0,
                Join::Plus if n < 1.0 => q + n,
                Join::Plus => n,
                Join::Times if fraction && self.last_was_number => q + n, // "1 1/2"
                Join::Times => q * n,
            },
        });
        self.join = Join::Times;
    }
}

/// The units a food is counted by, being its own name: "shrimp" of shrimp,
/// "tender" of chicken tenders.
fn is_own_name(food: &kb::Food, unit: &str) -> bool {
    std::iter::once(&food.name).chain(&food.aliases).any(|n| n.split_whitespace().any(|w| kb::singular(&w.to_lowercase()) == kb::singular(unit)))
}

/// The units foods define that only count something, being part of the names
/// of all the foods that have them. They need a number: "tender chicken"
/// isn't a tender.
fn counting_units() -> &'static HashSet<String> {
    static UNITS: OnceLock<HashSet<String>> = OnceLock::new();
    UNITS.get_or_init(|| {
        let all = || kb::kb().foods.iter().flat_map(|f| f.units.iter().map(move |u| (f, &u.0)));
        let spoken: HashSet<&String> = all().filter(|(f, u)| !is_own_name(f, u)).map(|(_, u)| u).collect();
        all().filter(|(_, u)| !spoken.contains(u)).map(|(_, u)| kb::singular(u)).collect()
    })
}

/// Every unit a food defines, by its singular: "medium", "patty".
fn food_units() -> &'static HashMap<String, String> {
    static UNITS: OnceLock<HashMap<String, String>> = OnceLock::new();
    UNITS.get_or_init(|| kb::kb().foods.iter().flat_map(|f| f.units.iter()).map(|u| (kb::singular(&u.0), u.0.clone())).filter(|u| !is_stop(&u.0)).collect())
}

/// A meal as typed: the foods found, in order, and the words that weren't.
pub fn parse_meal(text: &str) -> (Vec<Item>, Vec<String>, bool) {
    let kb = kb::kb();
    let toks = kb::tokenize(text);
    let word = |k: usize| toks.get(k).and_then(Tok::word);
    let mut items: Vec<Item> = Vec::new();
    let mut unknown: Vec<String> = Vec::new();
    let mut unknown_run: Vec<String> = Vec::new();
    let mut p = Pending::new();
    let mut after_with = false;
    // The last item in this part of the text that was given no amount of its own.
    let mut bare_item: Option<usize> = None;
    let mut leftovers = false;
    // Where the last food's name ended.
    let mut breath = usize::MAX;
    // "without cheese": the next food wasn't eaten.
    let mut without = false;
    // "gluten free …": what the next food is made without, and its words.
    let mut free: Vec<&'static FreeOf> = Vec::new();
    let mut free_words: Vec<String> = Vec::new();

    let flush_unknown = |run: &mut Vec<String>, unknown: &mut Vec<String>| {
        if !run.is_empty() {
            unknown.push(run.join(" "));
            run.clear();
        }
    };
    // Said after the food instead: "pizza (gluten free)".
    let free_the_last = |free: &mut Vec<&'static FreeOf>, free_words: &mut Vec<String>, items: &mut Vec<Item>| {
        if let Some(it) = items.last_mut() {
            it.free.append(free);
            free_words.clear();
        }
    };

    let mut i = 0;
    while i < toks.len() {
        let w = match &toks[i] {
            Tok::Sep => {
                // An amount with no food after it is the last food's ("coffee, 2 cups"),
                // or, with none before it either, the next one's ("2 cups, rice").
                if p.is_set() {
                    if let Some(b) = bare_item.take() {
                        apply_late(kb, &mut items[b], &p);
                        p = Pending::new();
                    } else if p.unit.is_none() {
                        p = Pending::new();
                    }
                }
                p.last_was_number = false;
                p.join = Join::Times;
                after_with = false;
                without = false;
                free_the_last(&mut free, &mut free_words, &mut items);
                flush_unknown(&mut unknown_run, &mut unknown);
                i += 1;
                continue;
            }
            Tok::Word(w, _) => w.clone(),
        };
        // Times of day aren't amounts: "7:30", "8 am", "coffee at 8".
        if w.contains(':') || numeral(&w).is_some() && matches!(word(i + 1), Some("am" | "pm" | "oclock")) {
            i += 1;
            continue;
        }
        if w == "at" && word(i + 1).and_then(numeral).is_some_and(|n| n.fract() == 0.0 && n <= 24.0) {
            i += 2;
            continue;
        }
        let found = kb.match_at(&toks, i).filter(|(len, _)| *len > 1 || numeral(&w).is_none())
            // "A sprinkle of cheese" is an amount; "sprinkles" are a topping.
            .filter(|(len, _)| *len > 1 || toks[i].raw().is_none_or(|r| !r.eq_ignore_ascii_case("sprinkle")));
        // "2 cloves garlic", "garlic (2 cloves)": not the spice.
        let of_garlic = w == "clove"
            && (toks[i + 1..].iter().map_while(Tok::word).take(3).any(|n| n == "garlic")
                || p.qty.is_some() && items.last().and_then(|it| it.food).is_some_and(|f| kb.food(f).name == "garlic"));
        let found = found.filter(|(len, _)| *len > 1 || !of_garlic);
        // "Gluten free pizza", unless that's a food of its own ("gluten free bread").
        if let Some((f, len)) = free_at(&toks, i) {
            let decaf = w.starts_with("decaf") && kb.match_at(&toks, i + 1).is_none();
            // A food of its own, but not when it's the start of a longer name
            // ("vegan cheese pizza", "vegan mozzarella pizza").
            let its_own = found.is_some_and(|(l, _)| {
                l > len.min(1) && kb.match_at(&toks, i + len).is_none_or(|(n, _)| len + n <= l) && kb.match_at(&toks, i + l).is_none()
            });
            if !decaf && !its_own {
                flush_unknown(&mut unknown_run, &mut unknown);
                free.push(f);
                free_words.extend(toks[i..i + len].iter().filter_map(|t| t.raw().map(str::to_string)));
                i += len;
                // Nothing right after it to be about: it's about the food before.
                if matches!(word(i), Some("and" | "with" | "w" | "but" | "plus")) {
                    free_the_last(&mut free, &mut free_words, &mut items);
                }
                continue;
            }
        }
        if let Some((len, f)) = found {
            flush_unknown(&mut unknown_run, &mut unknown);
            if without {
                // Not eaten; and "without cheese or onions" is neither.
                i += len;
                without = matches!(word(i), Some("or" | "nor"));
                p = Pending::new();
                continue;
            }
            // "Ribeye steak": one food, said twice.
            if i == breath && !p.is_set() && free.is_empty() {
                if let Some(last) = items.last_mut().filter(|it| it.food == Some(f)) {
                    for t in toks[i..i + len].iter().filter_map(Tok::raw) {
                        last.phrase.push(' ');
                        last.phrase.push_str(t);
                    }
                    i += len;
                    breath = i;
                    continue;
                }
            }
            // "A mango salsa", "2 turkey sandwiches": as many of what comes next, not
            // whole mangoes. ("6 shrimp pasta" and "3 egg omelette" are what they say.)
            let plural = |k: usize| toks.get(k).and_then(Tok::raw).is_some_and(|r| kb::singular(&r.to_lowercase()) != r.to_lowercase());
            p.kind = p.unit.is_none()
                && !plural(i + len - 1)
                && p.qty.is_some_and(|q| match kb.match_at(&toks, i + len) {
                    Some((n, next)) => next != f && (q <= 1.0 || plural(i + len + n - 1)),
                    None => false,
                });
            // "5 cucumber slices": the number is the slices'.
            let mut unit_after = 0;
            if p.qty.is_some() && p.unit.is_none() && !p.kind {
                if let Some(u) = word(i + len).filter(|u| matches!(*u, "slice" | "piece" | "wedge" | "strip" | "stick" | "spear" | "fillet" | "patty" | "bar")) {
                    if kb.food(f).unit_g(u).is_some() {
                        p.unit = Some((u.to_string(), None));
                        unit_after = 1;
                    }
                }
            }
            let phrase: Vec<String> = free_words.drain(..).chain(toks[i..i + len].iter().filter_map(|t| t.raw().map(str::to_string))).collect();
            let mut item = make_item(kb, f, &p, after_with, phrase.join(" "));
            item.free = std::mem::take(&mut free);
            // "Gluten free ham sandwich" is about the sandwich too: the foods
            // said in one breath are made the same way.
            if let Some(last) = items.last().filter(|_| i == breath && item.free.is_empty()) {
                item.free = last.free.clone();
            }
            // "toast x2"
            if word(i + len) == Some("x") {
                if let Some(n) = word(i + len + 1).and_then(numeral) {
                    item.grams *= n;
                    item.amount = format!("{} × {}", fmt_qty(n), item.amount);
                    i += 2;
                }
            }
            bare_item = if p.is_set() { None } else { Some(items.len()) };
            items.push(item);
            let next = Pending { qty: p.qty, size: p.size, ..Default::default() };
            p = if p.kind { next } else { Pending::new() };
            i += len + unit_after;
            breath = i;
            continue;
        }
        let w_o = w == "w" && word(i + 1) == Some("o");
        let hold_the = w == "hold" && word(i + 1) == Some("the");
        if w_o || hold_the || WITHOUT.contains(&w.as_str()) {
            flush_unknown(&mut unknown_run, &mut unknown);
            p = Pending::new();
            after_with = false;
            i += if w_o || hold_the { 2 } else { 1 };
            // "no added sugar", "without gluten": how a food is made.
            let added = word(i) == Some("added");
            let what = word(if added { i + 1 } else { i });
            let how = match what {
                Some("sugar") => added || word(i + 1) == Some("added"),
                Some("gluten" | "dairy" | "lactose" | "caffeine" | "alcohol" | "msg" | "meat") => true,
                _ => false,
            };
            match what.filter(|_| how).and_then(free_of) {
                Some(f) => {
                    i += if added || what == Some("sugar") { 2 } else { 1 };
                    free.push(f);
                    free_words.extend(f.text.split(' ').map(str::to_string));
                    // "Pho without msg" is about the pho; "no sugar added yogurt" about the yogurt.
                    if !matches!(toks.get(i), Some(Tok::Word(..))) || kb.match_at(&toks, i).is_none() {
                        free_the_last(&mut free, &mut free_words, &mut items);
                    }
                }
                None => without = true,
            }
            continue;
        }
        if WITH.contains(&w.as_str()) {
            after_with = true;
            flush_unknown(&mut unknown_run, &mut unknown);
            p = Pending::new();
            i += 1;
            continue;
        }
        if w == "leftover" {
            leftovers = true;
            i += 1;
            continue;
        }
        if matches!(w.as_str(), "fl" | "fluid") && matches!(word(i + 1), Some("oz" | "ounce")) {
            p.unit = Some(("fl oz".into(), Some(29.6)));
            p.last_was_number = false;
            i += 2;
            continue;
        }
        // "vitamin b12": not twelve of anything.
        if matches!(w.as_str(), "vitamin" | "vit") && word(i + 1).is_some_and(|l| l.len() == 1) {
            let len = if word(i + 2).and_then(numeral).is_some() { 3 } else { 2 };
            unknown_run.push(toks[i..i + len].iter().filter_map(Tok::raw).collect::<Vec<_>>().join(" "));
            i += len;
            continue;
        }
        if let Some(n) = numeral(&w) {
            flush_unknown(&mut unknown_run, &mut unknown);
            p.number(n, w.contains('/'));
            p.last_was_number = true;
            i += 1;
            continue;
        }
        p.last_was_number = false;
        // "100% orange juice", "85% lean beef"
        if w.ends_with('%') {
            i += 1;
            continue;
        }
        if p.qty.is_some() && matches!(w.as_str(), "and" | "to" | "or") {
            p.join = if w == "and" { Join::Plus } else { Join::Range };
            i += 1;
            continue;
        }
        if (w == "a" || w == "an") && p.qty.is_none() {
            // "a coffee" is an amount: a whole one, not a side.
            p.qty = Some(1.0);
            i += 1;
            continue;
        }
        if let Some(n) = number_word(&w) {
            p.number(n, false);
            i += 1;
            continue;
        }
        if let Some(s) = size_word(&w) {
            p.size *= s;
            i += 1;
            continue;
        }
        if let Some((name, g)) = generic_unit(&w) {
            p.unit = Some((name.to_string(), g));
            i += 1;
            continue;
        }
        if let Some(unit) = food_units().get(&w).filter(|_| w.len() > 2 && (p.qty.is_some() || !counting_units().contains(&w))) {
            p.unit = Some((unit.clone(), None));
            i += 1;
            continue;
        }
        if is_stop(&w) || w.len() <= 1 {
            i += 1;
            continue;
        }
        without = false;
        p.join = Join::Times;
        unknown_run.push(toks[i].raw().unwrap_or(&w).to_string());
        i += 1;
    }
    if p.is_set() {
        if let Some(b) = bare_item {
            apply_late(kb, &mut items[b], &p);
        }
    }
    free_the_last(&mut free, &mut free_words, &mut items);
    flush_unknown(&mut unknown_run, &mut unknown);
    (items, unknown, leftovers)
}

/// What a bare count of a food counts, and the grams of one: "6 shrimp",
/// "2 onions", "3 egg yolks". None when nothing says what one weighs.
fn counted(food: &kb::Food, phrase: &str) -> Option<(f64, String)> {
    let words: Vec<String> = phrase.split_whitespace().map(|w| kb::singular(&w.to_lowercase())).collect();
    // By the words used, the last being what it is ("egg yolks", "cherry tomatoes").
    for (k, w) in words.iter().enumerate().rev() {
        if let Some((u, g)) = food.units.iter().find(|(u, _)| kb::singular(u) == *w) {
            // "5 cherry tomatoes" aren't cherries, but "3 tacos al pastor" are tacos.
            let named = k + 1 == words.len() || u == food.serving_unit();
            return Some((*g, if named { u.clone() } else { String::new() }));
        }
    }
    if let Some(g) = food.unit_g("medium") {
        return Some((g, "medium".into()));
    }
    if let Some(g) = food.unit_g("whole") {
        return Some((g, String::new()));
    }
    // By its only name with a weight ("6 prawns" are shrimp), or a piece.
    let mut own = food.units.iter().skip(1).filter(|(u, _)| own_units(food).any(|o| o == u));
    match (own.next(), own.next()) {
        (Some((u, g)), None) => Some((*g, u.clone())),
        _ => food.unit_g("piece").map(|g| (g, "piece".into())),
    }
}

/// The units that are one of the food's whole names: "oyster" and "clam" of shellfish.
fn own_units(food: &kb::Food) -> impl Iterator<Item = &String> {
    food.units.iter().map(|u| &u.0).filter(|u| std::iter::once(&food.name).chain(&food.aliases).any(|n| kb::singular(&n.to_lowercase()) == kb::singular(u)))
}

/// A cup, tablespoon or teaspoon of a food that has only another of them.
fn by_volume(food: &kb::Food, unit: &str) -> Option<f64> {
    const TSP: [(&str, f64); 3] = [("cup", 48.0), ("tbsp", 3.0), ("tsp", 1.0)];
    let (_, want) = TSP.iter().find(|t| t.0 == unit)?;
    TSP.iter().find_map(|(u, n)| food.unit_g(u).map(|g| g / n * want))
}

/// The grams an amount of a food comes to, the amount in words, and whether
/// it was said rather than a serving taken for granted.
fn amount_grams(kb: &Kb, f: usize, p: &Pending, after_with: bool, phrase: &str) -> (f64, String, bool) {
    let food = kb.food(f);
    let q = p.qty.unwrap_or(1.0);
    let mut measured = p.qty.is_some();
    let (unit_g, unit_name) = match &p.unit {
        Some((u, g)) => match food.unit_g(u).or_else(|| by_volume(food, u)).or(*g) {
            Some(g) => (g, u.clone()),
            None => {
                measured = false;
                (food.serving_g(), u.clone())
            }
        },
        None => {
            if after_with && p.qty.is_none() {
                if let Some(side) = food.unit_g("side") {
                    return (side * p.size, "a little".into(), false);
                }
            }
            match p.qty.filter(|_| !p.kind).and_then(|_| counted(food, phrase)) {
                Some((g, u)) => (g, u),
                None => {
                    measured = false;
                    let unit = food.serving_unit();
                    // "10 blueberries", "8 gnocchi", "20 chickpeas": not that many cups or servings of them.
                    let small = matches!(unit, "cup" | "oz" | "tbsp" | "tsp") || unit == "serving" && (own_units(food).next().is_some() || food.unit_g("cup").is_some());
                    if q >= 3.0 && small && food.comp.get(T::Fluid) <= 0.0 {
                        return (food.serving_g() * p.size, format!("1 {unit}"), false);
                    }
                    (food.serving_g(), unit.to_string())
                }
            }
        }
    };
    let sized = if EXACT.contains(&unit_name.as_str()) { 1.0 } else { p.size };
    let grams = q * unit_g * sized;
    let size = if (p.size - 1.0).abs() > 1e-9 {
        if p.size < 0.5 {
            "a little ".to_string()
        } else if p.size < 1.0 {
            "small ".to_string()
        } else {
            "large ".to_string()
        }
    } else {
        String::new()
    };
    let text = match unit_name.as_str() {
        u if EXACT.contains(&u) => format!("{} {}", fmt_qty(q), unit_name),
        "" => fmt_qty(q),
        // "2 medium", "1 large" (of a food whose serving is a medium one).
        "small" | "medium" | "large" | "whole" => format!("{} {}", fmt_qty(q), if size.is_empty() { &unit_name } else { size.trim_end() }),
        _ => format!("{} {}{}", fmt_qty(q), size, plural(&unit_name, q)),
    };
    (grams, text, measured)
}

fn make_item(kb: &Kb, f: usize, p: &Pending, after_with: bool, phrase: String) -> Item {
    let (grams, amount, measured) = amount_grams(kb, f, p, after_with, &phrase);
    Item { food: Some(f), grams, phrase, amount, measured, ..Default::default() }
}

/// An amount given after the food ("coffee, 2 cups").
fn apply_late(kb: &Kb, item: &mut Item, p: &Pending) {
    if let Some(f) = item.food {
        (item.grams, item.amount, item.measured) = amount_grams(kb, f, p, false, &item.phrase);
    }
}

// ------------------------------------------------------------------ scoring

struct Scored {
    comps: Vec<Comp>,
    total: Comp,
}

/// The items' triggers, the meal-level ones worked out, and the nutrition
/// panel (when there is one) taking over from the estimates.
fn add_up(kb: &Kb, items: &mut Vec<Item>, panel: Option<&NutritionFacts>, leftovers: bool) -> Scored {
    let mut comps: Vec<Comp> = items
        .iter()
        .map(|it| match (it.food, it.presence_only) {
            (Some(f), false) => {
                let mut c = kb.food(f).comp_for(it.grams);
                take_out(&mut c, &it.free);
                c
            }
            _ => Comp::default(),
        })
        .collect();

    if let Some(panel) = panel {
        let pairs = [
            (T::Kcal, panel.kcal),
            (T::Carbs, panel.carbs_g),
            (T::Sugar, panel.sugar_g),
            (T::Added, panel.added_sugar_g),
            (T::Fiber, panel.fiber_g),
            (T::Fat, panel.fat_g),
            (T::Protein, panel.protein_g),
            (T::Sodium, panel.sodium_mg),
            (T::Potassium, panel.potassium_mg),
            (T::Caffeine, panel.caffeine_mg),
        ];
        let est_sugar: f64 = comps.iter().map(|c| c.get(T::Sugar)).sum();
        let mut rest = Comp::default();
        for (t, v) in pairs {
            let Some(v) = v else { continue };
            let est: f64 = comps.iter().map(|c| c.get(t)).sum();
            if est > 1e-6 {
                for c in comps.iter_mut() {
                    let x = c.get(t) * v / est;
                    c.set(t, x);
                }
            } else if v > 0.0 {
                rest.set(t, v);
            }
        }
        // Sucrose follows the panel's sugar.
        if let Some(s) = panel.sugar_g {
            if est_sugar > 1e-6 {
                for c in comps.iter_mut() {
                    let x = c.get(T::Sucrose) * s / est_sugar;
                    c.set(T::Sucrose, x);
                }
            }
        }
        if rest.0.iter().any(|v| *v > 0.0) {
            items.push(Item::default());
            comps.push(rest);
        }
    }

    if leftovers {
        let mut c = Comp::default();
        c.set(T::Histamine, 0.8);
        items.push(Item { phrase: "leftover".into(), ..Default::default() });
        comps.push(c);
    }

    // Per item: net carbs, starch and glycemic load.
    for (it, c) in items.iter().zip(comps.iter_mut()) {
        let carbs = c.get(T::Carbs);
        let fiber = c.get(T::Fiber);
        let sugar = c.get(T::Sugar);
        c.set(T::NetCarbs, (carbs - fiber).max(0.0));
        c.set(T::Starch, (carbs - sugar - fiber).max(0.0));
        let gi = it.food.map(|f| kb.food(f).gi_or_default()).unwrap_or(55.0);
        c.set(T::Gl, (carbs - fiber).max(0.0) * gi / 100.0);
        c.set(T::ArgExcess, (c.get(T::Arginine) - c.get(T::Lysine)).max(0.0));
    }
    let mut total = Comp::default();
    for c in &comps {
        total.add_scaled(c, 1.0);
    }
    // Lysine anywhere in the meal offsets arginine anywhere in it (cheese
    // with the nuts), so the meal's excess is worked out from its totals.
    total.set(T::ArgExcess, (total.get(T::Arginine) - total.get(T::Lysine)).max(0.0));
    // Protein, fat and fibre slow the sugar down: up to 40% less.
    let slow = (1.0 - 0.006 * (total.get(T::Protein) + total.get(T::Fat)) - 0.015 * total.get(T::Fiber)).clamp(0.6, 1.0);
    for c in comps.iter_mut() {
        let g = c.get(T::Gl) * slow;
        c.set(T::Gl, g);
    }
    total.set(T::Gl, total.get(T::Gl) * slow);
    Scored { comps, total }
}

fn item_label(kb: &Kb, it: &Item) -> String {
    match it.food {
        Some(f) => {
            let name = &kb.food(f).name;
            if it.phrase.is_empty() || kb::words(name) == kb::words(&it.phrase) {
                name.clone()
            } else {
                it.phrase.clone()
            }
        }
        None if it.phrase == "leftover" => "leftovers".into(),
        None => "the nutrition label".into(),
    }
}

fn cap_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Scores items for the chosen conditions.
pub fn score(items: Vec<Item>, unrecognized: Vec<String>, chosen: &[ChosenCondition], panel: Option<&NutritionFacts>, leftovers: bool) -> MealAnalysis {
    score_with(items, unrecognized, chosen, panel, leftovers, &[])
}

/// A medication being taken, by name, and what's known about it.
pub type TakenMed<'a> = (&'a str, &'static crate::meds::Class);

/// Scores items, and checks them against the medications being taken.
pub fn score_with(
    mut items: Vec<Item>,
    unrecognized: Vec<String>,
    chosen: &[ChosenCondition],
    panel: Option<&NutritionFacts>,
    leftovers: bool,
    meds: &[TakenMed],
) -> MealAnalysis {
    let kb = kb::kb();
    let coverage = if !items.iter().any(|i| i.food.is_some()) {
        Coverage::None
    } else if unrecognized.is_empty() {
        Coverage::Full
    } else {
        Coverage::Partial
    };
    let s = add_up(kb, &mut items, panel, leftovers);
    let total = &s.total;
    // A serving of each, however little was eaten: whether something's in it.
    let servings: Vec<Comp> = items
        .iter()
        .map(|it| {
            let mut c = it.food.map(|f| kb.food(f).comp).unwrap_or_default();
            take_out(&mut c, &it.free);
            c
        })
        .collect();

    let conds: Vec<(&Condition, Strictness)> =
        chosen.iter().filter_map(|c| conditions::by_id(&c.id).map(|cond| (cond, c.strictness))).collect();

    // item index → (condition index → net points), for trade-offs and swaps.
    let mut per_item: Vec<Vec<f64>> = vec![vec![0.0; conds.len()]; items.len()];
    let mut scores = Vec::new();
    let mut used_hidden: BTreeSet<usize> = BTreeSet::new();
    let mut food_notes: Vec<String> = Vec::new();

    for (ci, (cond, strict)) in conds.iter().enumerate() {
        let (half_k, floor_d) = match strict {
            Strictness::Relaxed => (2.0, -2.0),
            Strictness::Standard => (1.0, 0.0),
            Strictness::Strict => (0.5, 1.0),
        };
        let mut harm_keep = 1.0;
        let mut benefit = 0.0;
        let mut floor: f64 = 1.0;
        let mut reasons = Vec::new();
        let mut swaps: Vec<String> = Vec::new();
        for rule in &cond.rules {
            let load = total.get(rule.t);
            let x = (load - rule.above).max(0.0) / (rule.half * half_k);
            let pts = rule.max.abs() * (1.0 - 0.5f64.powf(x));
            // Present at all? (a food with a real serving's worth of it, however little was eaten)
            let present: Vec<usize> = if rule.floor > 0.0 {
                (0..items.len()).filter(|&i| items[i].food.is_some() && servings[i].get(rule.t) >= rule.floor_at).collect()
            } else {
                Vec::new()
            };
            let floored = !present.is_empty();
            if floored {
                floor = floor.max((rule.floor + floor_d).clamp(1.0, 10.0));
            }
            if pts < 0.25 && !floored {
                continue;
            }
            // Where it comes from, biggest first.
            let mut from: Vec<(usize, f64)> = s
                .comps
                .iter()
                .enumerate()
                .map(|(i, c)| (i, c.get(rule.t)))
                .filter(|(_, v)| *v > load * 0.04 && *v > 1e-9)
                .collect();
            from.sort_by(|a, b| b.1.total_cmp(&a.1));
            for &i in &present {
                if !from.iter().any(|f| f.0 == i) {
                    from.push((i, 0.0));
                }
            }
            for &(i, v) in &from {
                let share = if load > 1e-9 { v / load } else { 1.0 / from.len() as f64 };
                per_item[i][ci] += if rule.max > 0.0 { share * pts.max(if floored { 1.0 } else { 0.0 }) } else { -share * pts };
            }
            let hidden = from.iter().any(|(i, _)| items[*i].food.is_some_and(|f| kb.food(f).hidden.is_some()));
            if hidden || rule.max > 0.0 {
                for (i, _) in &from {
                    if let Some(f) = items[*i].food {
                        if kb.food(f).hidden.is_some() || !kb.food(f).recipe.is_empty() {
                            used_hidden.insert(*i);
                        }
                    }
                }
            }
            let detail = from
                .iter()
                .take(4)
                .map(|(i, v)| {
                    let it = &items[*i];
                    let amt = triggers::amount_text(rule.t, *v);
                    if amt.is_empty() || *v <= 0.0 {
                        item_label(kb, it)
                    } else {
                        format!("{} ({amt})", item_label(kb, it))
                    }
                })
                .collect::<Vec<_>>()
                .join(", ");
            if rule.max > 0.0 {
                harm_keep *= 1.0 - (pts / 9.0).min(1.0);
                // Swaps for the foods doing the damage.
                if pts >= 1.5 || floored {
                    for (i, v) in &from {
                        if let Some(f) = items[*i].food {
                            let food = kb.food(f);
                            if let Some(sw) = &food.swap {
                                if (load <= 0.0 || *v >= load * 0.3) && !swaps.iter().any(|s| s.contains(sw.as_str())) {
                                    swaps.push(format!("{}: {}", cap_first(&food.name), sw));
                                }
                            }
                            if let Some(n) = &food.note {
                                if !food_notes.contains(n) {
                                    food_notes.push(n.clone());
                                }
                            }
                        }
                    }
                }
                reasons.push(Reason {
                    text: rule.why.to_string(),
                    detail,
                    points: if floored { pts.max(rule.floor + floor_d - 1.0).min(9.0) } else { pts },
                    benefit: false,
                    hidden,
                });
            } else {
                benefit += pts;
                reasons.push(Reason { text: rule.why.to_string(), detail, points: pts, benefit: true, hidden: false });
            }
        }
        let harm = 9.0 * (1.0 - harm_keep);
        let exact = (1.0 + harm - benefit.min(3.0)).clamp(1.0, 10.0).max(floor);
        let score = (exact.round() as u8).clamp(1, 10);
        reasons.sort_by(|a, b| (b.benefit as u8).cmp(&(a.benefit as u8)).reverse().then(b.points.total_cmp(&a.points)));
        let notes: Vec<String> = cond
            .notes
            .iter()
            .filter(|(t, _)| total.get(*t) > 1e-6 || items.iter().any(|it| it.presence_only && it.food.is_some_and(|f| kb.food(f).comp.get(*t) > 0.0)))
            .map(|(_, n)| n.to_string())
            .fold(Vec::new(), |mut v, n| {
                if !v.contains(&n) {
                    v.push(n);
                }
                v
            });
        scores.push(ConditionScore {
            id: cond.id.to_string(),
            name: cond.name.to_string(),
            score,
            exact,
            level: level_of(score),
            reasons,
            notes,
            swaps,
        });
    }
    scores.sort_by(|a, b| b.exact.total_cmp(&a.exact));
    let overall = scores.iter().map(|s| s.score).max().unwrap_or(1);

    // A food that helps one health condition and harms another (diets and
    // allergies are yes-or-no matters, not trade-offs).
    let health = |c: usize| !matches!(conds[c].0.group, "Diets" | "Allergies & intolerances");
    let mut tradeoffs = Vec::new();
    for (i, row) in per_item.iter().enumerate() {
        if items[i].food.is_none() {
            continue;
        }
        let helps: Vec<&str> = row.iter().enumerate().filter(|(c, v)| health(*c) && **v <= -0.4).map(|(c, _)| conds[c].0.name).collect();
        let mut hurts: Vec<(usize, f64)> = row.iter().enumerate().filter(|(c, v)| health(*c) && **v >= 1.0).map(|(c, v)| (c, *v)).collect();
        hurts.sort_by(|a, b| b.1.total_cmp(&a.1));
        if !helps.is_empty() && !hurts.is_empty() {
            let names: Vec<&str> = hurts.iter().take(3).map(|(c, _)| conds[*c].0.name).collect();
            let more = if hurts.len() > 3 { format!(" (and {} more)", hurts.len() - 3) } else { String::new() };
            tradeoffs.push(format!(
                "{} helps with {}, but counts against {}{}.",
                cap_first(&item_label(kb, &items[i])),
                helps.join(" and "),
                names.join(" and "),
                more
            ));
        }
    }

    // Hidden triggers: label names that hide something that matters here
    // (or anything hidden, with no conditions chosen), and the hidden parts of dishes.
    let mut hidden: Vec<HiddenFinding> = Vec::new();
    let mut seen = HashSet::new();
    for (i, it) in items.iter().enumerate() {
        let Some(f) = it.food else { continue };
        let food = kb.food(f);
        let matters = conds.is_empty() || used_hidden.contains(&i) || per_item[i].iter().any(|v| *v >= 0.5);
        if !matters {
            continue;
        }
        if let Some(h) = &food.hidden {
            if seen.insert(food.name.clone()) {
                hidden.push(HiddenFinding { ingredient: if it.phrase.is_empty() { food.name.clone() } else { it.phrase.clone() }, explanation: h.clone() });
            }
        }
        for (p, _) in &food.recipe {
            let part = kb.food(*p);
            if let Some(h) = &part.hidden {
                // Only when the part carries something a chosen condition scores.
                let relevant = conds.is_empty()
                    || conds.iter().any(|(c, _)| c.rules.iter().any(|r| r.max > 0.0 && part.comp.get(r.t) > 0.0 && servings[i].get(r.t) > 0.0));
                if relevant && seen.insert(part.name.clone()) {
                    hidden.push(HiddenFinding {
                        ingredient: format!("{} (in {})", part.name, item_label(kb, it)),
                        explanation: h.clone(),
                    });
                }
            }
        }
    }

    let t = total;
    let totals = Totals {
        kcal: t.get(T::Kcal),
        carbs_g: t.get(T::Carbs),
        sugar_g: t.get(T::Sugar),
        added_sugar_g: t.get(T::Added),
        sucrose_g: t.get(T::Sucrose),
        fiber_g: t.get(T::Fiber),
        fat_g: t.get(T::Fat),
        protein_g: t.get(T::Protein),
        sodium_mg: t.get(T::Sodium),
        potassium_mg: t.get(T::Potassium),
        caffeine_mg: t.get(T::Caffeine),
        alcohol_g: t.get(T::Alcohol),
        glycemic_load: t.get(T::Gl),
        net_carbs_g: t.get(T::NetCarbs),
    };
    let dose_notes = dose_notes(&totals);

    let shown: Vec<&Item> = items.iter().filter(|it| it.food.is_some() && !it.presence_only).collect();
    let mut names: Vec<String> = Vec::new();
    for it in &shown {
        let n = cap_first(&kb.food(it.food.unwrap()).name);
        if !names.contains(&n) {
            names.push(n);
        }
    }
    let title = if names.len() > 3 { format!("{}, …", names[..3].join(", ")) } else { names.join(", ") };
    let analyzed = shown
        .iter()
        .map(|it| {
            let food = kb.food(it.food.unwrap());
            AnalyzedItem {
                phrase: it.phrase.clone(),
                food: food.name.clone(),
                grams: it.grams,
                amount: if it.amount.is_empty() { grams_text(it.grams) } else { format!("{} · {}", it.amount, grams_text(it.grams)) },
                parts: food.recipe.iter().map(|(p, _)| kb.food(*p).name.clone()).collect(),
            }
        })
        .collect();

    food_notes.truncate(4);
    let parts: Vec<(String, Comp)> =
        items.iter().zip(&s.comps).filter(|(it, _)| it.food.is_some()).map(|(it, c)| (item_label(kb, it), *c)).collect();
    let motility = crate::motility::meal_notes(total, &parts);
    let med_notes = med_notes(total, meds);
    MealAnalysis { title, items: analyzed, unrecognized, coverage, scores, overall, totals, dose_notes, tradeoffs, hidden, notes: food_notes, motility, med_notes }
}

/// What the medications being taken have to do with a meal's triggers.
pub fn med_notes(total: &Comp, meds: &[TakenMed]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (name, class) in meds {
        for (t, amount, note) in class.foods {
            let v = total.get(*t);
            if v > 1e-6 && v >= *amount {
                let line = format!("{name}: {note}");
                if !out.contains(&line) {
                    out.push(line);
                }
            }
        }
    }
    out
}

/// What stands out in the amounts, whatever the conditions.
pub fn dose_notes(t: &Totals) -> Vec<String> {
    let mut v = Vec::new();
    if t.added_sugar_g >= 25.0 {
        v.push(format!(
            "Very high in added sugar: {:.0} g (about {:.0} teaspoons). The WHO suggests keeping added sugar under 25 g a day.",
            t.added_sugar_g,
            t.added_sugar_g / 4.0
        ));
    } else if t.sugar_g >= 30.0 {
        let from = if t.added_sugar_g < 1.0 {
            ", all of it natural".to_string()
        } else {
            format!(", {:.0} g of it added", t.added_sugar_g)
        };
        v.push(format!("High in sugar: {:.0} g (about {:.0} teaspoons){from}.", t.sugar_g, t.sugar_g / 4.0));
    } else if t.added_sugar_g >= 12.0 {
        v.push(format!("Moderate added sugar: {:.0} g (about {:.0} teaspoons).", t.added_sugar_g, t.added_sugar_g / 4.0));
    }
    if t.sodium_mg >= 1150.0 {
        v.push(format!(
            "Very high in sodium: {:.0} mg — {:.0}% of the 2,300 mg daily limit in one go.",
            t.sodium_mg,
            t.sodium_mg / 23.0
        ));
    } else if t.sodium_mg >= 700.0 {
        v.push(format!("High in sodium: {:.0} mg ({:.0}% of a day's limit).", t.sodium_mg, t.sodium_mg / 23.0));
    }
    if t.caffeine_mg >= 200.0 {
        v.push(format!("{:.0} mg of caffeine: half or more of the 400 mg/day most adults can safely have.", t.caffeine_mg));
    } else if t.caffeine_mg >= 60.0 {
        v.push(format!("{:.0} mg of caffeine (a cup of coffee is about 95 mg).", t.caffeine_mg));
    }
    if t.alcohol_g >= 7.0 {
        let drinks = format!("{:.1}", t.alcohol_g / 14.0);
        let drinks = trim_zeros(&drinks);
        v.push(format!("{drinks} standard drink{} of alcohol ({:.0} g).", if drinks == "1" { "" } else { "s" }, t.alcohol_g));
    }
    if t.glycemic_load >= 30.0 {
        v.push(format!("A very high glycemic load ({:.0}): expect a big rise in blood sugar.", t.glycemic_load));
    } else if t.glycemic_load >= 20.0 {
        v.push(format!("A high glycemic load ({:.0}).", t.glycemic_load));
    }
    if t.kcal >= 1000.0 {
        v.push(format!("A large meal: about {:.0} kcal.", t.kcal));
    }
    if t.fat_g >= 35.0 {
        v.push(format!("High in fat: {:.0} g.", t.fat_g));
    }
    if t.fiber_g >= 8.0 {
        v.push(format!("A good amount of fibre: {:.0} g.", t.fiber_g));
    }
    v
}

/// The whole of it, from text.
pub fn analyze_text(text: &str, chosen: &[ChosenCondition]) -> MealAnalysis {
    analyze_text_with(text, chosen, &[])
}

pub fn analyze_text_with(text: &str, chosen: &[ChosenCondition], meds: &[TakenMed]) -> MealAnalysis {
    let (items, unknown, leftovers) = parse_meal(text);
    score_with(items, unknown, chosen, None, leftovers, meds)
}

/// Every trigger amount of a meal (for insights).
pub fn meal_comp(items: &mut Vec<Item>, panel: Option<&NutritionFacts>, leftovers: bool) -> (Comp, Vec<Comp>) {
    let s = add_up(kb::kb(), items, panel, leftovers);
    (s.total, s.comps)
}

pub fn n_triggers() -> usize {
    N
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cond(ids: &[&str]) -> Vec<ChosenCondition> {
        ids.iter().map(|id| ChosenCondition { id: id.to_string(), strictness: Strictness::Standard }).collect()
    }

    fn score_of(a: &MealAnalysis, id: &str) -> u8 {
        a.scores.iter().find(|s| s.id == id).unwrap().score
    }

    #[test]
    fn parses_amounts() {
        let (items, unknown, _) = parse_meal("2 slices whole wheat toast with butter, a large coffee");
        assert!(unknown.is_empty(), "{unknown:?}");
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].grams, 64.0);
        assert_eq!(items[1].grams, 7.0); // a pat of butter "with"
        assert!((items[2].grams - 240.0 * 1.4).abs() < 1e-6);
    }

    #[test]
    fn counts_by_the_piece() {
        let grams = |t: &str| parse_meal(t).0.iter().map(|i| i.grams.round()).collect::<Vec<_>>();
        // What one weighs, not a serving each.
        for (t, g) in [
            ("6 shrimp", 36.0),
            ("6 prawns", 36.0),
            ("6 oysters", 84.0),
            ("10 cherries", 80.0),
            ("12 almonds", 14.0),
            ("5 cherry tomatoes", 85.0),
            ("2 tomatoes", 246.0),
            ("half an avocado", 75.0),
            ("1 onion", 110.0),
            ("2 egg yolks", 34.0),
            ("3 dumplings", 75.0),
            ("1 soft pretzel", 115.0),
            ("10 baby carrots", 100.0),
            ("5 cucumber slices", 35.0),
            ("10 m&ms", 9.0),
            ("6 oreos", 68.0),
            ("a sleeve of oreos", 136.0),
            ("12 pringles", 23.0),
            ("3 pieces of baklava", 234.0),
            ("2 strawberry pop tarts", 104.0),
        ] {
            assert_eq!(grams(t), [g], "{t}");
        }
        // A cup of beans is a cup of them; "beans" alone, and a few, a serving (USDA's half cup).
        for (t, g) in [("1 cup black beans", 172.0), ("black beans", 86.0), ("6 black beans", 86.0), ("half a cup of lentils", 99.0), ("1 cup of cottage cheese", 226.0), ("2 cups of peas", 320.0)] {
            assert_eq!(grams(t), [g], "{t}");
        }
        // An amount, and a topping.
        assert_eq!(grams("a sprinkle of parmesan"), [2.0]);
        assert_eq!(grams("cupcake with sprinkles"), [113.0, 4.0]);
        // One serving, when nothing says what one weighs; drinks are counted.
        assert_eq!(grams("20 lentils"), [99.0]);
        assert_eq!(grams("6 coffees"), [1440.0]);
        // Not the spice.
        for t in ["2 cloves garlic", "garlic, 2 cloves", "2 cloves of minced garlic"] {
            assert_eq!(grams(t), [6.0], "{t}");
        }
        // The number is of the sandwiches, tacos and salsa.
        assert_eq!(grams("2 turkey sandwiches"), [240.0, 220.0]);
        assert_eq!(grams("a mango salsa"), [165.0, 32.0]);
        assert_eq!(grams("3 egg omelette"), [150.0, 150.0]);
        // A tender chicken isn't a chicken tender.
        assert_eq!(grams("tender chicken"), [120.0]);
        assert_eq!(grams("3 chicken tenders"), [135.0]);
        // A food's own cup, or one worked out from its spoon.
        assert_eq!(grams("1/4 cup walnuts"), [29.0]);
        assert_eq!(grams("3 cups popcorn"), [24.0]);
        assert_eq!(grams("half a cup of sugar"), [96.0]);
        assert_eq!(grams("10 oz new york strip steak"), [280.0]);
    }

    #[test]
    fn units_and_late_amounts() {
        let (items, _, _) = parse_meal("100g rice; coffee, 2 cups; half a bagel");
        assert_eq!(items[0].grams, 100.0);
        assert_eq!(items[1].grams, 480.0);
        assert_eq!(items[2].grams, 52.5);
    }

    /// The grams of the only food in a text.
    fn grams(text: &str) -> f64 {
        let (items, _, _) = parse_meal(text);
        assert_eq!(items.len(), 1, "{text}: {items:?}");
        items[0].grams
    }

    fn names(text: &str) -> Vec<&'static str> {
        parse_meal(text).0.iter().map(|i| kb::kb().food(i.food.unwrap()).name.as_str()).collect()
    }

    #[test]
    fn amounts_as_people_write_them() {
        // White rice: 158 g a cup; an egg: 50 g; cheddar: 28 g an ounce.
        for (text, cups) in [
            ("1 1/2 cups rice", 1.5), ("1½ cups rice", 1.5), ("1 and 1/2 cups of rice", 1.5), ("one and a half cups of rice", 1.5),
            ("a cup and a half of rice", 1.5), (".5 cup rice", 0.5), ("0.5 cup rice", 0.5), ("⅛ cup rice", 0.125), ("2 c. rice", 2.0),
            ("three quarters cup rice", 0.75), ("1 to 2 cups rice", 1.5), ("rice, 2 cups", 2.0), ("2 cups, rice", 2.0),
        ] {
            assert!((grams(text) - cups * 158.0).abs() < 0.01, "{text}: {}", grams(text));
        }
        for (text, eggs) in [
            ("2 to 3 eggs", 2.5), ("2 or 3 eggs", 2.5), ("two or three eggs", 2.5), ("2-3 eggs", 2.5), ("2 – 3 eggs", 2.5),
            ("half a dozen eggs", 6.0), ("two dozen eggs", 24.0), ("eggs (2)", 2.0), ("eggs x2", 2.0),
        ] {
            assert_eq!(grams(text), eggs * 50.0, "{text}");
        }
        assert_eq!(grams("2 oz. cheddar"), 56.0);
        assert_eq!(grams("2 8 oz steaks"), 16.0 * 28.0);
        assert_eq!(grams("a large 16 oz coffee"), 16.0 * 28.35);
        assert!((grams("2 lbs. beef") - 907.2).abs() < 0.01);
        assert_eq!(grams("1,000 g rice"), 1000.0);
        assert_eq!(grams("0,5 l milk"), 500.0);
        assert_eq!(names("toast, 1 tbsp. butter"), ["white bread", "butter"]);
        assert_eq!(parse_meal("toast, 1 tbsp. butter").0[1].grams, 14.0);
    }

    #[test]
    fn times_and_percentages_arent_amounts() {
        assert_eq!(grams("coffee at 8"), 240.0);
        assert_eq!(grams("8am coffee"), 240.0);
        assert_eq!(grams("8 a.m. coffee"), 240.0);
        assert_eq!(grams("7:30 coffee"), 240.0);
        assert_eq!(grams("7:30 pm: 2 cups coffee"), 480.0);
        assert_eq!(grams("coffee @ 9"), 240.0);
        assert_eq!(grams("100% orange juice"), grams("orange juice"));
        assert_eq!(grams("0% greek yogurt"), grams("greek yogurt"));
        assert_eq!(grams("85% lean ground beef"), grams("ground beef"));
        assert_eq!(grams("2% milk"), 244.0);
        assert_eq!(grams("2 milks"), 488.0);
        assert_eq!(grams("vitamin b12 and eggs"), 50.0);
        // One of anything is no stimulant.
        assert_eq!(names("1 1/2 cups rice"), ["white rice"]);
        assert_eq!(score_of(&analyze_text("1 cup rice, 1 tbsp. butter", &cond(&["arrhythmia"])), "arrhythmia"), 1);
    }

    #[test]
    fn foods_left_out_arent_counted() {
        assert_eq!(names("burger without cheese"), ["hamburger"]);
        assert_eq!(names("burger w/o cheese or onions, fries"), ["hamburger", "french fries"]);
        assert_eq!(names("coffee, no milk, no sugar"), ["coffee"]);
        assert_eq!(names("burger, hold the mayo"), ["hamburger"]);
        assert_eq!(names("salad with no croutons and chicken"), ["salad", "chicken"]);
        assert_eq!(names("no pulp orange juice"), ["orange juice"]);
        assert_eq!(names("no doz"), ["caffeine"]);
    }

    #[test]
    fn made_without_something() {
        let c = cond(&["gluten_free", "dairy_free", "vegan", "egg_free", "nut_free"]);
        let gf = |t: &str| score_of(&analyze_text(t, &c), "gluten_free");
        assert_eq!(gf("pizza"), 10);
        for t in ["gluten free pizza", "gluten-free pizza", "pizza (gluten free)", "pizza, gluten free", "pizza gluten free and coffee"] {
            assert_eq!(gf(t), 1, "{t}");
        }
        assert!(gf("gluten free pizza and a beer") >= 9, "only the pizza is gluten free");
        assert_eq!(score_of(&analyze_text("dairy free pizza", &c), "dairy_free"), 1);
        assert_eq!(score_of(&analyze_text("vegan cheese", &c), "vegan"), 1);
        for made in ["vegan cheese pizza", "vegan mozzarella pizza", "gluten free, vegan pizza", "plant based cheese"] {
            assert_eq!(score_of(&analyze_text(made, &c), "vegan"), 1, "{made}");
        }
        assert_eq!(gf("gluten free ham sandwich"), 1);
        assert!(gf("gluten free ham and a sandwich") >= 9);
        assert_eq!(score_of(&analyze_text("vegan burger", &c), "vegan"), 1);
        assert!(gf("vegan burger") >= 9);
        assert_eq!(names("egg free mayo"), ["mayonnaise"]);
        assert_eq!(score_of(&analyze_text("egg free mayo", &c), "egg_free"), 1);
        assert_eq!(names("nut free granola"), ["granola"]);
        assert_eq!(names("caffeine free coke"), ["soda"]);
        assert_eq!(analyze_text("caffeine free coke", &c).totals.caffeine_mg, 0.0);
        assert_eq!(names("decaf latte"), ["latte"]);
        assert_eq!(names("decaf"), ["decaf"]);
        let plain = analyze_text("yogurt", &c).totals;
        let less = analyze_text("no added sugar yogurt", &c).totals;
        assert!(less.added_sugar_g == 0.0 && less.sugar_g <= plain.sugar_g);
        assert_eq!(names("2 eggs, free range"), ["egg"]);
        assert_eq!(names("free range eggs"), ["egg"]);
    }

    #[test]
    fn amounts_read_well() {
        let amount = |t: &str| parse_meal(t).0[0].amount.clone();
        assert_eq!(amount("2 potatoes"), "2 medium");
        assert_eq!(amount("a large potato"), "1 large");
        assert_eq!(amount("3 tacos al pastor"), "3 tacos");
        assert_eq!(amount("2 cups of coffee"), "2 cups");
        assert_eq!(amount("5 cherry tomatoes"), "5");
        assert_eq!(amount("2 patties veggie burger"), "2 patties");
        assert_eq!(amount("⅛ cup honey"), "⅛ cup");
        assert_eq!(grams_text(0.5), "0.5 g");
        assert_eq!(grams_text(0.05), "0.05 g");
        assert_eq!(grams_text(0.0), "0 g");
        let t = Totals { alcohol_g: 14.0, sugar_g: 31.0, added_sugar_g: 24.0, ..Default::default() };
        let notes = dose_notes(&t);
        assert_eq!(notes[1], "1 standard drink of alcohol (14 g).");
        assert!(notes[0].contains("24 g of it added"), "{}", notes[0]);
    }

    #[test]
    fn whole_wheat_toast_is_near_ten_for_gluten() {
        let a = analyze_text("whole wheat toast", &cond(&["gluten_free"]));
        assert!(score_of(&a, "gluten_free") >= 9, "{:?}", a.scores);
    }

    #[test]
    fn a_little_garlic_is_middling_for_low_fodmap() {
        let a = analyze_text("a small amount of garlic", &cond(&["low_fodmap"]));
        let s = score_of(&a, "low_fodmap");
        assert!((4..=6).contains(&s), "{s}");
        let a = analyze_text("3 cloves of garlic", &cond(&["low_fodmap"]));
        assert!(score_of(&a, "low_fodmap") >= 8);
    }

    #[test]
    fn pho_is_a_headache_trigger() {
        let a = analyze_text("a bowl of pho", &cond(&["headache"]));
        assert!(score_of(&a, "headache") >= 8, "{:?}", a.scores);
        assert!(!a.hidden.is_empty());
    }

    #[test]
    fn coffee_helps_sibo_and_is_mixed_for_the_heart() {
        let a = analyze_text("a cup of coffee", &cond(&["sibo", "arrhythmia", "dysautonomia"]));
        assert_eq!(score_of(&a, "sibo"), 1);
        assert!(score_of(&a, "arrhythmia") <= 2);
        let sibo = a.scores.iter().find(|s| s.id == "sibo").unwrap();
        assert!(sibo.reasons.iter().any(|r| r.benefit));
        assert!(a.scores.iter().find(|s| s.id == "arrhythmia").unwrap().notes.iter().any(|n| n.contains("Taper")));
        let a = analyze_text("3 energy drinks", &cond(&["arrhythmia"]));
        assert!(score_of(&a, "arrhythmia") >= 9);
    }

    #[test]
    fn vegan_and_vegetarian() {
        let c = cond(&["vegan", "vegetarian"]);
        let a = analyze_text("cheese pizza", &c);
        assert_eq!(score_of(&a, "vegan"), 10);
        assert_eq!(score_of(&a, "vegetarian"), 1);
        let a = analyze_text("caesar salad", &c);
        assert!(score_of(&a, "vegetarian") >= 9, "anchovies");
        let a = analyze_text("rice and black beans with salsa", &c);
        assert_eq!(score_of(&a, "vegan"), 1);
    }

    #[test]
    fn dose_matters_for_sugar() {
        let c = cond(&["blood_sugar"]);
        let soda = analyze_text("a can of coke", &c);
        let eggs = analyze_text("2 eggs", &c);
        assert!(score_of(&soda, "blood_sugar") >= 6);
        assert_eq!(score_of(&eggs, "blood_sugar"), 1);
        let big = analyze_text("3 cans of coke", &c);
        assert!(score_of(&big, "blood_sugar") > score_of(&soda, "blood_sugar"));
        assert!(!big.dose_notes.is_empty());
    }

    #[test]
    fn salt_is_a_tradeoff() {
        let a = analyze_text("electrolyte drink, salted pretzels", &cond(&["dysautonomia", "hypertension"]));
        assert!(!a.tradeoffs.is_empty(), "{:?}", a);
    }

    #[test]
    fn unknown_words_are_reported() {
        let a = analyze_text("zorblax with rice", &cond(&["sibo"]));
        assert_eq!(a.unrecognized, vec!["zorblax"]);
    }

    #[test]
    fn coverage_says_how_much_was_recognised() {
        let c = cond(&["sibo"]);
        assert_eq!(analyze_text("rice", &c).coverage, Coverage::Full);
        assert_eq!(analyze_text("zorblax with rice", &c).coverage, Coverage::Partial);
        assert_eq!(analyze_text("zorblax", &c).coverage, Coverage::None);
    }

    #[test]
    fn spanish_joining_words() {
        let (items, unknown, _) = parse_meal("pollo con arroz y frijoles");
        assert!(unknown.is_empty(), "{unknown:?}");
        let names: Vec<&str> = items.iter().map(|i| kb::kb().food(i.food.unwrap()).name.as_str()).collect();
        assert_eq!(names, vec!["chicken", "white rice", "black beans"]);
        // "con" works like "with": a side's worth of salsa.
        let (items, unknown, _) = parse_meal("huevos con salsa");
        assert!(unknown.is_empty(), "{unknown:?}");
        assert_eq!(kb::kb().food(items[0].food.unwrap()).name, "egg");
        assert_eq!(items[1].grams, 32.0);
        // Names with joining words in them still match whole.
        let (items, _, _) = parse_meal("cafe con leche, arroz con pollo, pico de gallo");
        let names: Vec<&str> = items.iter().map(|i| kb::kb().food(i.food.unwrap()).name.as_str()).collect();
        assert_eq!(names, vec!["latte", "arroz con pollo", "salsa"]);
    }

    #[test]
    fn huevos_con_chorizo_is_eggs_and_fresh_chorizo() {
        let c = cond(&["egg_free", "histamine", "headache"]);
        let a = analyze_text("huevos con chorizo", &c);
        assert!(a.unrecognized.is_empty(), "{:?}", a.unrecognized);
        assert!(score_of(&a, "egg_free") >= 9);
        // Fresh Mexican chorizo isn't fermented: far less tyramine than the dry-cured Spanish kind.
        let spanish = analyze_text("60 g spanish chorizo", &c);
        assert!(score_of(&a, "headache") < score_of(&spanish, "headache"));
        assert!(score_of(&a, "histamine") < score_of(&spanish, "histamine"));
    }

    #[test]
    fn sucrose_and_honey() {
        let c = cond(&["sucrose"]);
        assert!(score_of(&analyze_text("a tablespoon of sugar", &c), "sucrose") >= 7);
        assert!(score_of(&analyze_text("a teaspoon of honey", &c), "sucrose") <= 2);
    }
}
