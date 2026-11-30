//! What foods are made of, as far as DietRx is concerned: nutrients in real
//! units (grams, milligrams) and the compounds that set off each condition.
//!
//! Every food in the knowledge base (`data/foods.txt`) gives its amount of
//! each trigger per default serving; a meal adds them up; each condition
//! weighs them (`conditions.rs`).
//!
//! Units: nutrients are in grams, sodium, potassium, caffeine and the like in
//! milligrams, iodine and selenium in micrograms. The compounds without a
//! practical unit are in *levels*: 1.0 is a serving that clearly carries the
//! compound (a cup of bone broth for histamine, a bacon rasher's worth of
//! nitrite), 2 to 3 a rich source, fractions a trace.

/// Every trigger, in the order of the composition array.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(usize)]
pub enum T {
    Kcal,
    Carbs,
    Fiber,
    Sugar,
    Added,
    Sucrose,
    Fat,
    Protein,
    Sodium,
    Potassium,
    Caffeine,
    Alcohol,
    Gluten,
    Lactose,
    Dairy,
    Fructan,
    Gos,
    Fructose,
    Sorbitol,
    Mannitol,
    Polyol,
    Prebiotic,
    Sulfur,
    Glutamate,
    GluAdded,
    Nucleotide,
    Tyramine,
    Histamine,
    Liberator,
    Dao,
    Nitrite,
    Sulfite,
    Aspartame,
    Meat,
    Fish,
    Shellfish,
    Slaughter,
    Egg,
    Honey,
    Animal,
    MaybeAnimal,
    Soy,
    Peanut,
    Treenut,
    Nightshade,
    Goitrogen,
    Iodine,
    Selenium,
    Licorice,
    Stimulant,
    Omega3,
    Purine,
    Oxalate,
    Capsaicin,
    Acidic,
    Mint,
    Cocoa,
    Carbonation,
    Allium,
    Coffee,
    Ginger,
    Fluid,
    Grapefruit,
    Salicylate,
    Arginine,
    Lysine,
    /// A food's own effect on gut movement beyond what its other triggers
    /// explain (kiwi, prunes): + speeds, − slows. A level, signed.
    Motility,
    // Worked out from the others for the whole meal (never in foods.txt).
    /// Glycemic load, softened by the meal's protein, fat and fibre.
    Gl,
    /// Carbohydrate less fibre.
    NetCarbs,
    /// Carbohydrate that isn't sugar or fibre.
    Starch,
    /// Arginine beyond the lysine that comes with it (for cold sores).
    ArgExcess,
}

pub const N: usize = T::ArgExcess as usize + 1;

/// The triggers foods.txt may set (all but the derived ones).
pub const STORED: usize = T::Gl as usize;

pub struct Info {
    pub t: T,
    /// The key in foods.txt.
    pub key: &'static str,
    /// What it is, for people: "free glutamate (MSG and its hidden forms)".
    pub label: &'static str,
    /// The unit amounts are shown in ("g", "mg", "µg"), or "" for levels.
    pub unit: &'static str,
}

macro_rules! info {
    ($($t:ident $key:literal $unit:literal $label:literal;)*) => {
        pub const INFO: [Info; N] = [$(Info { t: T::$t, key: $key, unit: $unit, label: $label }),*];
    };
}

info! {
    Kcal "kcal" "kcal" "calories";
    Carbs "carbs" "g" "carbohydrate";
    Fiber "fiber" "g" "fibre";
    Sugar "sugar" "g" "sugars";
    Added "added" "g" "added sugars";
    Sucrose "sucrose" "g" "sucrose (table sugar)";
    Fat "fat" "g" "fat";
    Protein "protein" "g" "protein";
    Sodium "sodium" "mg" "sodium";
    Potassium "potassium" "mg" "potassium";
    Caffeine "caffeine" "mg" "caffeine";
    Alcohol "alcohol" "g" "alcohol";
    Gluten "gluten" "mg" "gluten";
    Lactose "lactose" "g" "lactose";
    Dairy "dairy" "" "milk protein (casein, whey)";
    Fructan "fructan" "g" "fructans";
    Gos "gos" "g" "galacto-oligosaccharides (GOS)";
    Fructose "fructose" "g" "excess fructose";
    Sorbitol "sorbitol" "g" "sorbitol";
    Mannitol "mannitol" "g" "mannitol";
    Polyol "polyol" "g" "sugar alcohols";
    Prebiotic "prebiotic" "g" "added prebiotic fibre (inulin, FOS)";
    Sulfur "sulfur" "" "sulfur-rich foods";
    Glutamate "glutamate" "mg" "free glutamate";
    GluAdded "glu_added" "" "added glutamate (MSG or a hidden form)";
    Nucleotide "nucleotide" "" "flavour-enhancing nucleotides";
    Tyramine "tyramine" "mg" "tyramine";
    Histamine "histamine" "" "histamine";
    Liberator "liberator" "" "histamine liberators";
    Dao "dao" "" "DAO blockers";
    Nitrite "nitrite" "" "nitrites and nitrates";
    Sulfite "sulfite" "" "sulfites";
    Aspartame "aspartame" "mg" "aspartame";
    Meat "meat" "" "meat or poultry";
    Fish "fish" "" "fish";
    Shellfish "shellfish" "" "shellfish";
    Slaughter "slaughter" "" "slaughter by-products (gelatin, lard, rennet, carmine)";
    Egg "egg" "" "egg";
    Honey "honey" "" "honey";
    Animal "animal" "" "other animal-derived ingredients";
    MaybeAnimal "maybe_animal" "" "possibly animal-derived ingredients";
    Soy "soy" "" "soy";
    Peanut "peanut" "" "peanut";
    Treenut "treenut" "" "tree nuts";
    Nightshade "nightshade" "" "nightshades";
    Goitrogen "goitrogen" "" "goitrogens";
    Iodine "iodine" "µg" "iodine";
    Selenium "selenium" "µg" "selenium";
    Licorice "licorice" "" "licorice (glycyrrhizin)";
    Stimulant "stimulant" "" "stimulants besides caffeine";
    Omega3 "omega3" "g" "omega-3 (EPA, DHA)";
    Purine "purine" "mg" "purines";
    Oxalate "oxalate" "mg" "oxalate";
    Capsaicin "capsaicin" "" "chilli heat";
    Acidic "acidic" "" "acidic foods";
    Mint "mint" "" "mint";
    Cocoa "cocoa" "" "cocoa";
    Carbonation "carbonation" "" "fizz";
    Allium "allium" "" "garlic and onion";
    Coffee "coffee" "" "coffee";
    Ginger "ginger" "" "ginger";
    Fluid "fluid" "ml" "fluid";
    Grapefruit "grapefruit" "" "grapefruit";
    Salicylate "salicylate" "mg" "salicylates";
    Arginine "arginine" "mg" "arginine";
    Lysine "lysine" "mg" "lysine";
    Motility "motility" "" "foods that move the gut";
    Gl "gl" "" "glycemic load";
    NetCarbs "net_carbs" "g" "net carbs";
    Starch "starch" "g" "starch";
    ArgExcess "arg_excess" "mg" "arginine beyond lysine";
}

pub fn by_key(key: &str) -> Option<T> {
    INFO[..STORED].iter().find(|i| i.key == key).map(|i| i.t)
}

pub fn info(t: T) -> &'static Info {
    &INFO[t as usize]
}

/// An amount of every trigger.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Comp(pub [f64; N]);

impl Default for Comp {
    fn default() -> Self {
        Comp([0.0; N])
    }
}

impl Comp {
    pub fn get(&self, t: T) -> f64 {
        self.0[t as usize]
    }
    pub fn set(&mut self, t: T, v: f64) {
        self.0[t as usize] = v;
    }
    pub fn add_scaled(&mut self, other: &Comp, k: f64) {
        for i in 0..N {
            self.0[i] += other.0[i] * k;
        }
    }
    pub fn scaled(&self, k: f64) -> Comp {
        let mut c = Comp::default();
        c.add_scaled(self, k);
        c
    }
}

/// An amount for people: "1.2 g", "450 mg", "a lot" for levels.
pub fn amount_text(t: T, v: f64) -> String {
    let i = info(t);
    if i.unit.is_empty() {
        return String::new();
    }
    let n = if v >= 100.0 {
        format!("{:.0}", v)
    } else if v >= 10.0 {
        format!("{:.0}", v)
    } else if v >= 1.0 {
        format!("{:.1}", v).trim_end_matches(".0").to_string()
    } else {
        format!("{:.2}", v).trim_end_matches('0').trim_end_matches('.').to_string()
    };
    format!("{n} {}", i.unit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_is_in_order() {
        for (i, inf) in INFO.iter().enumerate() {
            assert_eq!(inf.t as usize, i, "{}", inf.key);
        }
    }

    #[test]
    fn amounts() {
        assert_eq!(amount_text(T::Sugar, 38.2), "38 g");
        assert_eq!(amount_text(T::Fructan, 0.25), "0.25 g");
        assert_eq!(amount_text(T::Sodium, 1450.0), "1450 mg");
        assert_eq!(amount_text(T::Histamine, 2.0), "");
    }
}
