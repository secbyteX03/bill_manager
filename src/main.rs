use std::io;

// Structs
struct Bill {
    name: String,
    amount: f64,
}

// Helper to find index
fn find_bill_index(bills: &[Bill], name: &str) -> Option<usize> {
    bills.iter().position(|bill| bill.name == name)
}

// Helper for input
fn get_input() -> String {
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).unwrap();
    buffer.trim().to_string()
}

// STAGE 1: Add Bill Function
fn add_bill(bills: &mut Vec<Bill>) {
    println!("Bill name (type 'back' to cancel):");
    let name = get_input();
    if name == "back" { return; } // STAGE 3: Back requirement

    println!("Bill amount (Kshs):");
    let amount: f64 = get_input().parse().unwrap_or(0.0);
    
    bills.push(Bill { name, amount });
    println!("Bill added!");
}

// STAGE 1: View Bills Function
fn view_bills(bills: &Vec<Bill>) {
    println!("\n--- Current Bills ---");
    if bills.is_empty() {
        println!("(No bills found)");
    } else {
        for bill in bills {
            println!("Name: {}, Amount: Kshs {:.2}", bill.name, bill.amount);
        }
    }
}

// STAGE 2: Remove Bill Function
fn remove_bill(bills: &mut Vec<Bill>) {
    println!("Enter name to remove (type 'back' to cancel):");
    let name = get_input();
    if name == "back" { return; }

    if let Some(index) = find_bill_index(bills, &name) {
        bills.remove(index);
        println!("Bill removed successfully.");
    } else {
        println!("Error: Bill not found.");
    }
}

// STAGE 3: Edit Bill Function
fn edit_bill(bills: &mut Vec<Bill>) {
    println!("Enter name of bill to edit (type 'back' to cancel):");
    let name = get_input();
    if name == "back" { return; }

    if let Some(index) = find_bill_index(bills, &name) {
        println!("Enter new name (press Enter to keep '{}'):", name);
        let new_name = get_input();
        if !new_name.is_empty() {
            bills[index].name = new_name;
        }

        println!("Enter new amount (current: Kshs {}):", bills[index].amount);
        let new_amount_str = get_input();
        if !new_amount_str.is_empty() {
            let amount: f64 = new_amount_str.parse().unwrap_or(bills[index].amount);
            bills[index].amount = amount;
        }
        println!("Bill updated successfully!");
    } else {
        println!("Error: Bill not found.");
    }
}

fn main() {
    let mut bills: Vec<Bill> = Vec::new();

    loop {
        println!("\n------------------------------");
        println!("        BILL MANAGER          ");
        println!("------------------------------");
        println!("1. Add Bill");
        println!("2. View Bills");
        println!("3. Remove Bill");
        println!("4. Edit Bill");
        println!("5. Exit");
        println!("\nEnter selection:");

        match get_input().as_str() {
            "1" => add_bill(&mut bills),
            "2" => view_bills(&bills),
            "3" => remove_bill(&mut bills),
            "4" => edit_bill(&mut bills),
            "5" => {
                println!("Thank you for using this, Goodbye!");
                break;
            }
            _ => println!("Invalid option, please try again."),
        }
    }
}
