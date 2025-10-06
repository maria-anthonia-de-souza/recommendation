use crate::data::Recipe;
use crate::variables::{Mood, TimeOfDay, Weather};

pub fn rec(mood: Mood, weather: Weather, time: TimeOfDay) -> Recipe {
    let mut scores = vec![
        (Recipe::ICED_MATCHA_LATTE, 0),
        (Recipe::STRAWBERRY_MATCHA_LATTE, 0),
        (Recipe::DOUBLE_SHOT_MATCHA, 0),
        (Recipe::HOJICHA_HOT_CHOCOLATE, 0),
        (Recipe::DIRTY_MATCHA_LATTE, 0),
    ];
    for (recipe, score) in &mut scores {
        match mood {
            Mood::Happy => {
                if *recipe == Recipe::ICED_MATCHA_LATTE {
                    *score += 3;
                }
                if *recipe == Recipe::STRAWBERRY_MATCHA_LATTE {
                    *score += 2;
                }
            }
            Mood::Relaxed => {
                if *recipe == Recipe::HOJICHA_HOT_CHOCOLATE {
                    *score += 3;
                }
                if *recipe == Recipe::ICED_MATCHA_LATTE {
                    *score += 1;
                }
            }
            Mood::Sleepy => {
                if *recipe == Recipe::DIRTY_MATCHA_LATTE {
                    *score += 3;
                }
                if *recipe == Recipe::DOUBLE_SHOT_MATCHA {
                    *score += 1;
                }
            }
              Mood::Normal => {
                if *recipe == Recipe::DIRTY_MATCHA_LATTE {
                    *score += 3;
                }
                if *recipe == Recipe::DOUBLE_SHOT_MATCHA{
                    *score += 1;
                }
            }
        }
        match weather{
            Weather::Hot => {
                if *recipe == Recipe::ICED_MATCHA_LATTE {
                    *score += 2;
                }
                if *recipe == Recipe::STRAWBERRY_MATCHA_LATTE {
                    *score += 1;
                }
            }
            Weather::Cold => {
                if *recipe == Recipe::HOJICHA_HOT_CHOCOLATE {
                    *score += 2;
                }
                if *recipe == Recipe:: DOUBLE_SHOT_MATCHA {
                    *score += 1;
                }
            }
            Weather::Rainy => {
                if *recipe == Recipe::HOJICHA_HOT_CHOCOLATE {
                    *score += 2;
                }
                if *recipe == Recipe::DIRTY_MATCHA_LATTE {
                    *score += 1;
                }
            }
              Weather::Snowy => {
                if *recipe == Recipe::HOJICHA_HOT_CHOCOLATE {
                    *score += 2;
                }
                if *recipe == Recipe::DOUBLE_SHOT_MATCHA{
                    *score += 1;
                }
            }

        }

          match time{
            TimeOfDay::Morning => {
                if *recipe == Recipe::DIRTY_MATCHA_LATTE {
                    *score += 2;
                }
                if *recipe == Recipe::DOUBLE_SHOT_MATCHA {
                    *score += 1;
                }
            }
            TimeOfDay::Afternoon => {
               
                if *recipe == Recipe:: STRAWBERRY_MATCHA_LATTE{
                    *score += 2;
                }
            }
            TimeOfDay::Evening => {
                if *recipe == Recipe::HOJICHA_HOT_CHOCOLATE {
                    *score += 2;
                }
            
            }


        }

    }
      // Sort by score descending and return top recipe
    scores.sort_by_key(|(_, score)| -*score);
    scores[0].0
}
