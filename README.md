# Bill Manager

A command-line bill management application for tracking personal expenses and bills built with rust.

## Features

- **Add Bills**: Add new bills with name and amount
- **View Bills**: Display all existing bills with their details
- **Remove Bills**: Delete bills by name
- **Edit Bills**: Modify existing bill names and amounts
- **Interactive Menu**: User-friendly command-line interface
- **Cancel Operations**: Go back/cancel functionality at any point

## Requirements

- Rust 2024 edition
- No external dependencies

## Usage

1. Clone the repository:
   ```bash
   git clone https://github.com/secbyteX03/bill_manager.git
   ```
2. Navigate to the bill_manager directory:
   ```bash
   cd bill_manager
   ```
3. Run the application:
   ```bash
   cargo run
   ```
4. Follow the on-screen menu options:
   - `1`: Add a new bill
   - `2`: View all bills
   - `3`: Remove a bill
   - `4`: Edit an existing bill
   - `5`: Exit the application

## Project Structure

```
bill_manager/
├── src/
│   └── main.rs          # Main application logic
├── Cargo.toml           # Project configuration
├── Cargo.lock           # Dependency lock file
└── README.md            # This file
```

## Implementation Details

- **Data Structure**: Uses `Vec<Bill>` to store bill information
- **Error Handling**: Graceful handling of invalid inputs and operations
- **User Experience**: Clear prompts, feedback messages, and intuitive navigation
- **Modularity**: Each menu option implemented as a separate function

## Bill Structure

Each bill contains:
- `name`: String - The bill identifier
- `amount`: f64 - The amount owed (in Kshs)

## Example Usage

```
------------------------------
        BILL MANAGER          
------------------------------
1. Add Bill
2. View Bills
3. Remove Bill
4. Edit Bill
5. Exit

Enter selection:
1
Bill name (type 'back' to cancel):
Electricity Bill
Bill amount (Kshs):
2500
Bill added!
```

