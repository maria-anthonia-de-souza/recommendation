mod data;
mod recommender;
mod utils;
mod variables;
use clap::Parser;
use recommender::rec;
use std::io;
use variables::{Mood, TimeOfDay, Weather};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    mood: Option<String>,

    #[arg(short, long)]
    weather: Option<String>,

    #[arg(short, long)]
    timeofday: Option<String>,
}

fn main() {
    let args = Args::parse();
    fn ask(prompt: &str) -> String {
        println!("{}", prompt);
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        input.trim().to_string()
    }
    
    let mood_str = args
        .mood
        .unwrap_or_else(|| ask("How are you feeling? (Relaxed, Happy, Sleepy, Normal)"));
    let weather_str = args
        .weather
        .unwrap_or_else(|| ask("What's the weather like? (Hot, Cold, Rainy, Snowy)"));
    let time_str = args
        .timeofday
        .unwrap_or_else(|| ask("What time of day is it? (Morning, Afternoon, Evening)"));

    let mood = match mood_str.as_str() {
        "Relaxed" => Mood::Relaxed,
        "Happy" => Mood::Happy,
        "Sleepy" => Mood::Sleepy,
        "Normal" => Mood::Normal,
        _ => {
            println!("Invalid mood: {}", mood_str);
            return;
        }
    };

    let weather = match weather_str.as_str() {
        "Hot" => Weather::Hot,
        "Rainy" => Weather::Rainy,
        "Cold" => Weather::Cold,
        "Snowy" => Weather::Snowy,

        _ => {
            println!("Invalid weather: {}", weather_str);
            return;
        }
    };

    let time = match time_str.as_str() {
        "Morning" => TimeOfDay::Morning,
        "Afternoon" => TimeOfDay::Afternoon,
        "Evening" => TimeOfDay::Evening,
        _ => {
            println!("Invalid time_of_day: {}", time_str);
            return;
        }
    };

    let recipe = rec(mood, weather, time);
    println!("Recommendation: {}", recipe.name);
    println!("Ingredients: {:?}", recipe.ingredients);
}
