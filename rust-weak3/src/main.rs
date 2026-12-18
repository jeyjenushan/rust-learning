#[derive(Debug)]
struct Book {
    title: String,
    is_available: bool,
}

impl Book {
    fn new(title: String, is_available: bool) -> Self {
        Self {
            title: title,
            is_available: is_available,
        }
    }

    fn is_book_available(&self) -> bool {
        self.is_available
    }

    fn update_book_available(&mut self) -> bool {
        self.is_available = !self.is_available;
        self.is_available
    }
}

fn main() {
    let mut book = Book::new(String::from("Software engineering"), true);

    println!("{book:?}");

    let is_availability = book.is_book_available();
    println!("The book could be avaialble : {}", is_availability);

    let is_change_availability = book.update_book_available();
    println!("The book could be avaialble : {}", is_change_availability);
}
