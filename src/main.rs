mod game;

use game::Country::Country;

use std::io;

fn main() {
    let finland = Country::new(String::from("Finland"), 5_600_000, 900_000, vec![], false);
    let sweden = Country::new(String::from("Sweden"), 10_000_000, 200_000, vec![], false);
    let norway = Country::new(String::from("Norway"), 5_500_000, 100_000, vec![], false);
    let denmark = Country::new(String::from("Denmark"), 6_000_000, 50_000, vec![], false);

    println!("| 1) Finland | 2) Sweden | 3) Norway | 4) Denmark |");
    println!("Choose your country: ");

    let mut syöte = String::new();

    io::stdin()
        .read_line(&mut syöte)
        .expect("Virhe luetessa syötevirtaa");

    let valinta: u32 = syöte.trim().parse().expect("Error parsing choice");

    match valinta {
        1 => finland.print(),
        2 => sweden.print(),
        3 => norway.print(),
        4 => denmark.print(),
        _ => println!("Unknown choice"),
    }
}
