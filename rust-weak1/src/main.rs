fn main() {
    //Part 1
    println!("Rust week 1");
    println!("My first run program executable.");
    //Part2
    let name: &str = "Jenushan";
    let completed_lessons: u8 = 2;

    let mut practice_minutes: u16 = 30;
    practice_minutes = practice_minutes + 15;

    let temperature_celsius: f64 = 28.5;
    let is_learning_rust: bool = true;
    let grade: char = 'A';

    println!("Name: {}", name);
    println!("Completed lessons: {}", completed_lessons);
    println!("Practice minutes: {}", practice_minutes);
    println!("Temperature: {} C", temperature_celsius);
    println!("Learning Rust: {}", is_learning_rust);
    println!("Grade: {}", grade);
    //part3
    let course: (&str, u8, bool) = ("software engineering", 14, true);
    let studyHours: [u8; 5] = [12, 23, 43, 44, 3];
    println!("First value of the studyhours: {} ", studyHours[0]);
    println!("Last value of the studyHours: {}", studyHours[4]);
    let [a, b, c] = [10, 20, 30];
    println!("THE VALUES ARE : {},{},{}", a, b, c);
}
