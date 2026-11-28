fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn main() {
    for f in [-40.0, 32.0, 98.6, 212.0] {
        println!("{f}°F = {:.1}°C", fahrenheit_to_celsius(f));
    }
    for c in [-40.0, 0.0, 37.0, 100.0] {
        println!("{c}°C = {:.1}°F", celsius_to_fahrenheit(c));
    }
}
