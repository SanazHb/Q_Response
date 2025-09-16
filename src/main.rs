fn main() {
    'main_loop: loop {
        println!("Enter the number of input data:");
        let mut data: String = String::new();
        std::io::stdin()
            .read_line(&mut data)
            .expect("Failed to read line.");
        let n: usize = data.trim().parse().expect("Please enter a valid number:");
        if n > 1 && n <= 10 {
            let o_char = "o".repeat(n);
            println!("Result => W{}W", o_char);
            continue;
        } else {
            println!("you didn't enter a valid number.");
            println!("Try again?yes/no");
            let mut answer = String::new();
            std::io::stdin()
                .read_line(&mut answer)
                .expect("Enter yes or no!");
            if answer.trim().to_lowercase() != "yes" {
                println!("Goodbye!");
                break 'main_loop;
            } else {
                continue 'main_loop;
            }
        }
    }
}
