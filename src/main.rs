use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};

const FILE_PATH: &str = "contacts.json";

#[derive(Serialize, Deserialize, Debug)]
struct Contact {
    name: String,
    phone: String,
    email: String,
}

fn load_contacts() -> Vec<Contact> {
    let data = fs::read_to_string(FILE_PATH);
    match data {
        Ok(content) => serde_json::from_str(&content).unwrap_or(Vec::new()),
        Err(_) => Vec::new(),
    }
}

fn save_contacts(contacts: &Vec<Contact>) {
    let json = serde_json::to_string_pretty(contacts).expect("Failed to serialize");
    fs::write(FILE_PATH, json).expect("Failed to write file");
}

fn add_contact(contacts: &mut Vec<Contact>) {
    let mut name = String::new();
    let mut phone = String::new();
    let mut email = String::new();

    print!("Enter name: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut name).unwrap();

    print!("Enter phone: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut phone).unwrap();

    print!("Enter email: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut email).unwrap();

    let contact = Contact {
        name: name.trim().to_string(),
        phone: phone.trim().to_string(),
        email: email.trim().to_string(),
    };

    contacts.push(contact);
    save_contacts(contacts);
    println!("✅ Contact added successfully!");
}

fn list_contacts(contacts: &Vec<Contact>) {
    if contacts.is_empty() {
        println!("No contacts found.");
        return;
    }

    for (i, c) in contacts.iter().enumerate() {
        println!(
            "{}. {} | {} | {}",
            i + 1,
            c.name,
            c.phone,
            c.email
        );
    }
}

fn search_contact(contacts: &Vec<Contact>) {
    let mut query = String::new();
    print!("Enter name to search: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut query).unwrap();

    let query = query.trim().to_lowercase();
    let mut found = false;

    for c in contacts {
        if c.name.to_lowercase().contains(&query) {
            println!("{} | {} | {}", c.name, c.phone, c.email);
            found = true;
        }
    }

    if !found {
        println!("❌ No matching contact found.");
    }
}

fn delete_contact(contacts: &mut Vec<Contact>) {
    let mut name = String::new();
    print!("Enter name to delete: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut name).unwrap();

    let name = name.trim().to_lowercase();
    let before = contacts.len();

    contacts.retain(|c| c.name.to_lowercase() != name);

    if contacts.len() < before {
        save_contacts(contacts);
        println!("🗑️ Contact deleted.");
    } else {
        println!("❌ Contact not found.");
    }
}

fn main() {
    let mut contacts = load_contacts();

    loop {
        println!("\n📇 Contact Manager");
        println!("1. Add Contact");
        println!("2. List Contacts");
        println!("3. Search Contact");
        println!("4. Delete Contact");
        println!("5. Exit");

        let mut choice = String::new();
        print!("Choose option: ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => add_contact(&mut contacts),
            "2" => list_contacts(&contacts),
            "3" => search_contact(&contacts),
            "4" => delete_contact(&mut contacts),
            "5" => {
                println!("👋 Goodbye!");
                break;
            }
            _ => println!("Invalid option"),
        }
    }
}
