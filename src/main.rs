use sigmaos_mail_manager::{Account, Filter, MailManager, Security};
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/mail-manager.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/mail-manager.json"))
}

fn parse_security(s: &str) -> Security {
    match s {
        "tls" => Security::Tls,
        "starttls" => Security::StartTls,
        _ => Security::None,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands: add-account, remove-account, list-accounts, set-default, add-filter, remove-filter, list-filters, path");
        process::exit(1);
    }

    let mut mgr = MailManager::new(state_path())?;

    match args[1].as_str() {
        "add-account" => {
            if args.len() < 10 {
                eprintln!("Usage: {} add-account <email> <name> <imap-server> <imap-port> <imap-sec> <smtp-server> <smtp-port> <smtp-sec>", args[0]);
                process::exit(1);
            }
            let account = Account {
                id: args[2].clone(),
                name: args[3].clone(),
                email: args[2].clone(),
                imap_server: args[4].clone(),
                imap_port: args[5].parse()?,
                imap_security: parse_security(&args[6]),
                smtp_server: args[7].clone(),
                smtp_port: args[8].parse()?,
                smtp_security: parse_security(&args[9]),
                enabled: true,
                signature: None,
            };
            mgr.add_account(account);
            mgr.save()?;
            println!("Account added");
        }
        "remove-account" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-account <email>", args[0]);
                process::exit(1);
            }
            mgr.remove_account(&args[2])?;
            mgr.save()?;
            println!("Account removed");
        }
        "list-accounts" => {
            for a in mgr.accounts.values() {
                println!("{} - {} - enabled: {}", a.email, a.name, a.enabled);
            }
        }
        "set-default" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-default <email>", args[0]);
                process::exit(1);
            }
            mgr.set_default_account(&args[2])?;
            mgr.save()?;
            println!("Default account set");
        }
        "add-filter" => {
            if args.len() < 7 {
                eprintln!(
                    "Usage: {} add-filter <id> <account> <name> <condition> <action>",
                    args[0]
                );
                process::exit(1);
            }
            mgr.add_filter(Filter {
                id: args[2].clone(),
                account_id: args[3].clone(),
                name: args[4].clone(),
                condition: args[5].clone(),
                action: args[6].clone(),
                enabled: true,
            });
            mgr.save()?;
            println!("Filter added");
        }
        "remove-filter" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-filter <id>", args[0]);
                process::exit(1);
            }
            mgr.remove_filter(&args[2]);
            mgr.save()?;
            println!("Filter removed");
        }
        "list-filters" => {
            for f in &mgr.filters {
                println!("{} - {} - {} -> {}", f.id, f.name, f.condition, f.action);
            }
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
