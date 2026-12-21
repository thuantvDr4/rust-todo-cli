mod error;
use error::TodoError;

use std::io::{self, Write};

mod todo_list;
use todo_list::TodoList;

const DATA_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tasks.txt");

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

fn main() {
    let mut todo = TodoList::new();
    // load file
    if let Err(e) = todo.load(DATA_FILE) {
        println!("Lỗi khi tải dữ liệu: {}", e);
    } else {
        println!("Đã tải dữ liệu từ file: {}", DATA_FILE);
        todo.list();
    }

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
            Ok(cmd) => match cmd {
                Command::Add(title) => {
                    let id = todo.add(&title);
                    println!("Đã thêm task với id: {}", id);
                }
                Command::Complete(id) => match todo.complete(id) {
                    Ok(_) => println!("Đã hoàn thành task với id: {}", id),
                    Err(e) => println!("Lỗi: {}", e),
                },
                Command::Delete(id) => match todo.delete(id) {
                    Ok(_) => println!("Đã xóa task với id: {}", id),
                    Err(e) => println!("Lỗi: {}", e),
                },
                Command::List => {
                    todo.list();
                }
                Command::Quit => {
                    break;
                }
                Command::Save => {
                    if let Err(e) = todo.save(DATA_FILE) {
                        println!("Lỗi khi lưu dữ liệu: {}", e);
                    } else {
                        println!("Đã lưu dữ liệu vào file: {}", DATA_FILE);
                    }
                }
                Command::Load => {
                    if let Err(e) = todo.load(DATA_FILE) {
                        println!("Lỗi khi tải dữ liệu: {}", e);
                    } else {
                        println!("Đã tải dữ liệu từ file: {}", DATA_FILE);
                    }
                }

                Command::Edit(id, new_title) => match todo.edit(id, &new_title) {
                    Ok(_) => println!("Đã chỉnh sửa task với id: {}", id),
                    Err(e) => println!("Lỗi: {}", e),
                },
            },

            Err(e) => {
                println!("Lỗi: {}", e);
            }
        }
    }

    println!("-----END");
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
