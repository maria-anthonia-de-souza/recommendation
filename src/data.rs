#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Recipe {
    pub name: &'static str,
    pub ingredients: &'static [&'static str],
}

impl Recipe {
    pub const ICED_MATCHA_LATTE: Recipe = Recipe {
        name: "Iced Matcha Latte",
        ingredients: &["Ceremonial Matcha", "Coconut Milk", "Ice"],
    };

    pub const STRAWBERRY_MATCHA_LATTE: Recipe = Recipe {
        name: "Strawberry Matcha Latte",
        ingredients: &[
            "Ceremonial Matcha",
            "Coconut Milk",
            "Strawberry Puree",
            "Ice",
        ],
    };

    pub const HOJICHA_HOT_CHOCOLATE: Recipe = Recipe {
        name: "Hojicha Hot Chocolate",
        ingredients: &["Hojicha", "Hot Water", "Cocoa Powder", "Milk"],
    };

    pub const DOUBLE_SHOT_MATCHA: Recipe = Recipe {
        name: "Double Shot Matcha",
        ingredients: &["Double shot of Ceremonial Matcha", "Hot Water"],
    };

    pub const DIRTY_MATCHA_LATTE: Recipe = Recipe {
        name: "Dirty Matcha Latte",
        ingredients: &["Shot of Espresso", "Ceremonial Matcha", "Milk", "Ice"],
    };
}

// pub fn recipe(){
//     vec![
//         Recipe {name: "Iced Matcha Latte", ingredients: vec!["Ceremonial Matcha", "Coconut Milk", "Ice"]},
//         Recipe {name: "Strawberry Matcha Latte", ingredients: vec!["Ceremonial Matcha", "Coconut Milk", "Strawberry Puree", "Ice"]},
//         Recipe {name: "Hojitcha Hot Chocolate", ingredients: vec!["Hojitcha", "Hot Water", "Cocoa Powder", "Milk"]},
//         Recipe {name: "Double Shot Matcha", ingredients: vec!["Double shot of Ceremonial matcha", "Hot Water"]},
//         Recipe {name: "Dirty Matcha Latte", ingredients: vec!["Shot of Espresso", "Ceremonial Matcha", "Milk", "Ice"]}
//     ]
// }
