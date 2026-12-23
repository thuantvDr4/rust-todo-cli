use clap::{Parser, Subcommand};

mod error;
use error::TodoError;

use std::{
    io::{self, Write},
    process::ExitCode,
};

mod todo_list;
use todo_list::TodoList;

const DATA_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tasks.json");

/// Quản lý danh sách việc cần làm
#[derive(Parser)]
#[command(name = "todo", version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Thêm task mới
    Add {
        #[arg(required = true)]
        title: Vec<String>,
    },
    /// Đánh dấu task đã hoàn thành
    Done { id: u32 },
    /// Xóa task
    Delete { id: u32 },
    /// Đổi tên task
    Edit {
        id: u32,
        #[arg(required = true)]
        title: Vec<String>,
    },
    /// Hiện danh sách task
    List,
}

#[derive(Debug, PartialEq)]
enum Command {
    Add(String),
    Complete(u32),
    Delete(u32),
    List,
    Quit,
    Save,
    Load,
    Edit(u32, String),
}

//--- Đổi Commands sang Command
impl From<Commands> for Command {
    fn from(c: Commands) -> Self {
        match c {
            Commands::Add { title } => Command::Add(title.join(" ")),
            Commands::Done { id } => Command::Complete(id),
            Commands::Edit { id, title } => Command::Edit(id, title.join(" ")),
            Commands::Delete { id } => Command::Delete(id),
            Commands::List => Command::List,
        }
    }
}

// ----phân tích chuỗi nhập thành Command.
fn parse_command(input: &str) -> Result<Command, TodoError> {
    let input = input.trim();
    let (cmd, arg) = match input.split_once(' ') {
        Some((c, a)) => (c, a.trim()),
        None => (input, ""),
    };

    match cmd {
        "add" => {
            if arg.is_empty() {
                Err(TodoError::MissingTitle)
            } else {
                Ok(Command::Add(arg.to_string()))
            }
        }
        "done" => parse_id(arg).map(Command::Complete),
        "delete" => parse_id(arg).map(Command::Delete),
        "list" => Ok(Command::List),
        "quit" => Ok(Command::Quit),
        "save" => Ok(Command::Save),
        "load" => Ok(Command::Load),
        "edit" => {
            // tách "2 Mua sữa" thành id_str = "2", new_title = "Mua sữa"
            let (id_str, new_title) = match arg.split_once(" ") {
                Some((i, n)) => (i, n.trim()),
                None => return Err(TodoError::MissingTitle),
            };
            let id = parse_id(id_str)?;
            Ok(Command::Edit(id, new_title.to_string()))
        }
        _ => Err(TodoError::UnknownCommand(cmd.to_string())),
    }
}

// fn parse id
fn parse_id(arg: &str) -> Result<u32, TodoError> {
    arg.parse::<u32>().map_err(|_| TodoError::InvalidId)
}

fn execute(todo: &mut TodoList, cmd: Command) -> Result<bool, TodoError> {
    match cmd {
        Command::Add(title) => {
            let id = todo.add(&title);
            println!("Đã thêm task với id: {}", id);
            Ok(true)
        }
        Command::Complete(id) => {
            todo.complete(id)?;
            println!("Đã hoàn thành task với id: {id}");
            Ok(true)
        }

        Command::Edit(id, new_title) => {
            todo.edit(id, &new_title)?;
            println!("Đã chỉnh sửa task với id: {}", id);
            Ok(true)
        }

        Command::Delete(id) => {
            todo.delete(id)?;
            println!("Đã xóa task với id: {}", id);
            Ok(true)
        }

        Command::Save => {
            if let Err(e) = todo.save(DATA_FILE) {
                println!("Lỗi khi lưu dữ liệu: {}", e);
            } else {
                println!("Đã lưu dữ liệu vào file: {}", DATA_FILE);
            }
            Ok(false)
        }

        Command::Load => {
            if let Err(e) = todo.load(DATA_FILE) {
                println!("Lỗi khi tải dữ liệu: {}", e);
            } else {
                println!("Đã tải dữ liệu từ file: {}", DATA_FILE);
            }
            Ok(false)
        }

        Command::List => {
            todo.list();
            Ok(false)
        }

        Command::Quit => Ok(false),
    }
}

fn run_interactive(todo: &mut TodoList) {
    todo.list();
    println!(
        "Todo List - lệnh add <tên task> | done <id> | delete <id> | edit <id> <tên mới> | list | save | load | quit"
    );
    loop {
        print!("> ");

        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).unwrap() == 0 {
            break;
        }

        // match parse_command(&input)
        match parse_command(input.trim()) {
            Ok(Command::Quit) => break,
            Ok(cmd) => {
                if let Err(e) = execute(todo, cmd) {
                    println!("Lỗi: {e}");
                }
            }

            Err(e) => {
                println!("Lỗi: {}", e);
            }
        }
    }
}

fn run_once(todo: &mut TodoList, cmd: Command) -> ExitCode {
    match execute(todo, cmd) {
        Ok(true) => match todo.save(DATA_FILE) {
            // có thay đổi thì tự lưu
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("Lỗi khi lưu dữ liệu: {e}");
                ExitCode::FAILURE
            }
        },
        Ok(false) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Lỗi: {e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let mut todo = TodoList::new();
    // load file
    if let Err(e) = todo.load(DATA_FILE) {
        eprintln!("Lỗi khi tải dữ liệu: {}", e);
        return ExitCode::FAILURE;
    }

    //loop
    match cli.command {
        None => {
            run_interactive(&mut todo);
            ExitCode::SUCCESS
        }
        Some(c) => run_once(&mut todo, c.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clap_gop_title_nhieu_tu() {
        let cli = Cli::try_parse_from(["todo", "add", "Mua", "sữa"]).unwrap();
        assert_eq!(
            Command::from(cli.command.unwrap()),
            Command::Add("Mua sữa".into())
        );
    }

    #[test]
    fn clap_bao_loi() {
        assert!(Cli::try_parse_from(["todo", "done", "abc"]).is_err());
        assert!(Cli::try_parse_from(["todo", "add"]).is_err());
        assert!(Cli::try_parse_from(["todo", "xyz"]).is_err());
    }

    #[test]
    fn parse_edit() {
        assert_eq!(
            parse_command("edit 2 Mua sữa tươi"),
            Ok(Command::Edit(2, "Mua sữa tươi".into()))
        );
        assert_eq!(parse_command("edit 2"), Err(TodoError::MissingTitle)); // thiếu tên mới
        assert_eq!(parse_command("edit abc x"), Err(TodoError::InvalidId)); // id không phải số
    }

    #[test]
    fn parse_cac_lenh() {
        assert_eq!(
            parse_command("add Mua sữa"),
            Ok(Command::Add("Mua sữa".into()))
        );
        assert_eq!(parse_command("done 3"), Ok(Command::Complete(3)));
        assert_eq!(parse_command("delete 2"), Ok(Command::Delete(2)));
        assert_eq!(parse_command("list"), Ok(Command::List));
        assert_eq!(parse_command("quit"), Ok(Command::Quit));
    }

    #[test]
    fn parse_loi() {
        assert_eq!(parse_command("add"), Err(TodoError::MissingTitle)); // thiếu tên
        assert_eq!(parse_command("done abc"), Err(TodoError::InvalidId)); // id không phải số
        assert_eq!(
            parse_command("xyz"),
            Err(TodoError::UnknownCommand("xyz".into()))
        ); // lệnh lạ
    }

    #[test]
    fn execute_bao_thay_doi() {
        let mut t = TodoList::new();
        assert_eq!(execute(&mut t, Command::Add("A".into())), Ok(true));
        assert_eq!(execute(&mut t, Command::List), Ok(false));
        assert_eq!(
            execute(&mut t, Command::Complete(99)),
            Err(TodoError::NotFound(99))
        );

        assert_eq!(
            execute(&mut t, Command::Edit(99, "x".into())),
            Err(TodoError::NotFound(99))
        );
    }
}
