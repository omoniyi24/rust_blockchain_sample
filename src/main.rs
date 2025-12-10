#[macro_use]
extern crate serde_derive;

use std::io;
use std::process;
use std::io::Write;

mod blockchain;

fn main() {

    let mut miner_addr = String::new();
    let mut difficulty = String::new();
    let mut choice = String::new();

    print!("Enter miner address: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut miner_addr).expect("Failed to read line");
    print!("Enter mining difficulty (e.g., 4): ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut difficulty).expect("Failed to read line");
    let difficulty: u32 = match difficulty.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            eprintln!("Please enter a valid number for difficulty.");
            process::exit(1);
        }
    };
    println!("Generating genesis block.");
    let mut chain = blockchain::Chain::new(miner_addr.trim().to_string(), difficulty);

    loop {
        println!("Menu");
        println!("1. New Transaction");
        println!("2. Mine Block");
        println!("3. Change Difficulty");
        println!("4. Change Reward");
        println!("0. Exit");
        print!("Enter your choice: ");
        io::stdout().flush().unwrap();
        choice.clear();
        io::stdin().read_line(&mut choice).expect("Failed to read line");
        println!("");

        match choice.trim().parse().unwrap() {
            0 =>
                {
                    println!("Exiting...");
                    process::exit(0);
                },
            1 => {
                let mut sender = String::new();
                let mut receiver = String::new();
                let mut amount = String::new();

                print!("Enter sender address: ");
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut sender).expect("Failed to read line");
                print!("Enter receiver address: ");
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut receiver).expect("Failed to read line");
                print!("Enter amount: ");
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut amount).expect("Failed to read line");

                let res = chain.new_transaction(sender.trim().to_string(),
                                                receiver.trim().to_string(),
                                                amount.trim().parse().unwrap());

                match res {
                    true => println!("Transaction added successfully.\n"),
                    false => println!("Failed to add transaction.\n"),
                }


            },
            2 => {
                println!("Generating block.");
                let res = chain.generate_new_block();
                match res {
                    true => println!("Block mined successfully.\n"),
                    false => println!("Failed to mine block.\n"),
                }
            },
            3 => {
                let mut new_difficulty = String::new();
                print!("Enter new difficulty: ");
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut new_difficulty).expect("Failed to read line");
                let res = chain.update_difficulty(new_difficulty.trim().parse().unwrap());
                match res {
                    true => println!("Difficulty updated successfully.\n"),
                    false => println!("Failed to update difficulty.\n"),
                }
            },
            4 => {
                let mut new_reward = String::new();
                print!("Enter new reward: ");
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut new_reward).expect("Failed to read line");
                let res = chain.update_reward(new_reward.trim().parse().unwrap());
                match res {
                    true => println!("Reward updated successfully.\n"),
                    false => println!("Failed to update reward.\n"),
                }
            },
            _ => println!("Invalid choice. Please try again.\n"),
        }
    }
}
