use std::io::{self, Write};

const DATA_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tasks.txt");
#[derive(Debug, PartialEq)]
enum TodoError {
    NotFound(u32),          // không tìm thấy task
    InvalidId,              // id không phải số
    MissingTitle,           // thiếu tên task
    UnknownCommand(String), //lệnh lạ, kèm tên lệnh đã gõ
}

impl std::fmt::Display for TodoError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            TodoError::NotFound(id) => write!(f, "Không tìm thấy id: {id}"),
            TodoError::InvalidId => write!(f, "ID không hợp lệ"),
            TodoError::MissingTitle => write!(f, "Thiếu tên task"),
            TodoError::UnknownCommand(cmd) => write!(f, "Lệnh không hợp lệ: {cmd}"),
        }
    }
}

struct Task {
    id: u32,
    title: String,
    done: bool,
}

struct TodoList {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TodoList {
    //tạo TodoList rỗng, next_id bắt đầu từ 1
    fn new() -> Self {
        TodoList {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    // add a new tasks to the list
    fn add(&mut self, title: &str) -> u32 {
        let id = self.next_id;
        let task = Task {
            id,
            title: title.to_string(),
            done: false,
        };
        self.tasks.push(task);
        self.next_id += 1;

        // return the id of the new task
        //or return self.next_id;
        id
    }

    // complete a task by id
    fn complete(&mut self, id: u32) -> Result<(), TodoError> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))?;
        task.done = true;
        Ok(())
    }

    // delete a task by id
    fn delete(&mut self, id: u32) -> Result<(), TodoError> {
        let index = self
            .tasks
            .iter()
            .position(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))?;

        self.tasks.remove(index);

        Ok(())
    }

    // list all tasks
    fn list(&self) -> &[Task] {
        if self.tasks.is_empty() {
            println!("Danh sách task trống");
            return &[];
        }

        for task in &self.tasks {
            println!(
                "{}: {} [{}]",
                task.id,
                task.title,
                if task.done { "X" } else { " " }
            );
        }
        &self.tasks
    }

    // save tasks to a file
    fn save(&self, path: &str) -> io::Result<()> {
        let mut file = std::fs::File::create(path)?;
        for task in &self.tasks {
            writeln!(file, "{}|{}|{}", task.id, task.title, task.done)?;
        }
        Ok(())
    }

    // load tasks from a file
    fn load(&mut self, path: &str) -> io::Result<()> {
        if !std::path::Path::new(path).exists() {
            return Ok(());
        }

        let content = std::fs::read_to_string(path)?;
        self.tasks.clear();
        self.next_id = 1;

        for line in content.lines() {
            // dòng có dạng: id|title|done
            let Some((id, rest)) = line.split_once("|") else {
                continue;
            };

            let Some((title, done)) = rest.rsplit_once("|") else {
                continue;
            };

            let Ok(id) = id.parse::<u32>() else {
                continue;
            };

            self.tasks.push(Task {
                id,
                title: title.to_string(),
                done: done == "true",
            });
            self.next_id = self.next_id.max(id + 1);
        }

        Ok(())
    }

    // edit a task by id
    fn edit(&mut self, id: u32, new_title: &str) -> Result<(), TodoError> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))?;

        // update title
        task.title = new_title.to_string();
        Ok(())
    }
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
        "Todo List - lệnh add <tên task> | done <id> | delete <id>, edit <id> <tên mới>, list, quit"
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

    fn temp_path(name: &str) -> String {
        std::env::temp_dir()
            .join(format!("todo_cli{name}.txt"))
            .to_str()
            .unwrap()
            .to_string()
    }

    #[test]
    fn hien_thi_loi() {
        assert_eq!(TodoError::NotFound(5).to_string(), "Không tìm thấy id: 5");
    }

    #[test]
    fn edit_doi_ten_task() {
        let mut t = TodoList::new();
        let id = t.add("Cũ");
        assert!(t.edit(id, "Mới").is_ok());
        assert_eq!(t.list()[0].title, "Mới");
        assert_eq!(t.edit(99, "Lỗi"), Err(TodoError::NotFound(99)));

        assert_eq!(
            parse_command("edit 2 Mua sữa"),
            Ok(Command::Edit(2, "Mua sữa".into()))
        )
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
    fn add_tang_id() {
        let mut t = TodoList::new();
        assert_eq!(t.add("Học Rust"), 1);
        assert_eq!(t.add("Đọc Zero2Prod"), 2);
        assert_eq!(t.list().len(), 2);
        assert!(!t.list()[0].done);
    }

    #[test]
    fn complete_ok_va_loi() {
        let mut t = TodoList::new();
        let id = t.add("A");
        assert!(t.complete(id).is_ok());
        assert!(t.list()[0].done);
        assert_eq!(t.complete(99), Err(TodoError::NotFound(99)));
    }

    #[test]
    fn delete_ok_va_loi() {
        let mut t = TodoList::new();
        let id = t.add("A");
        t.add("B");
        assert_eq!(t.delete(id), Ok(()));
        assert_eq!(t.list().len(), 1);
        assert_eq!(t.list()[0].title, "B");
        assert_eq!(t.delete(id), Err(TodoError::NotFound(id)));
    }

    #[test]
    fn id_khong_dung_lai_sau_khi_xoa() {
        let mut t = TodoList::new();
        let a = t.add("A");
        t.delete(a).unwrap();
        assert_eq!(t.add("B"), 2);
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

    //Test save: Ý tưởng: lưu xong, đọc file lên và so với nội dung mong đợi.
    #[test]
    fn save_ghi_dung_noi_dung() {
        // chuan bị
        let path = temp_path("save");
        let mut t = TodoList::new();
        t.add("A");
        let id = t.add("B");
        t.complete(id).unwrap();

        // thuc hien
        t.save(&path).unwrap();

        // so sanh
        let content = std::fs::read_to_string(&path).unwrap();
        assert_eq!(content, "1|A|false\n2|B|true\n");

        // don file tam
        std::fs::remove_file(&path).unwrap();
    }

    // Test load:  tự tạo file bằng tay, rồi gọi load và kiểm tra danh sách.
    #[test]
    fn load_doc_dung_noi_dung() {
        let path = temp_path("load");
        std::fs::write(&path, "1|A|false\n2|B|true\n").unwrap();

        //thuc hien
        let mut t = TodoList::new();
        t.load(&path).unwrap();

        //so sanh
        assert_eq!(t.list().len(), 2);
        assert_eq!(t.list()[0].title, "A");
        assert!(!t.list()[0].done);
        assert_eq!(t.list()[1].title, "B");
        assert!(t.list()[1].done);
        assert_eq!(t.next_id, 3);

        // don file tam
        std::fs::remove_file(&path).unwrap();
    }

    // Bước 4: Test lưu rồi tải lại (round trip)
    #[test]
    fn save_load_round_trip() {
        //chuan bi
        let path = temp_path("round_trip");

        let mut t1 = TodoList::new();
        t1.add("A");
        t1.add("a|b");
        let id = t1.add("B");
        t1.complete(id).unwrap();

        // save
        t1.save(&path).unwrap();

        // load
        let mut t2 = TodoList::new();
        t2.load(&path).unwrap();

        // so sanh
        assert_eq!(t1.list().len(), t2.list().len());
        for (task1, task2) in t1.list().iter().zip(t2.list().iter()) {
            assert_eq!(task1.id, task2.id);
            assert_eq!(task1.title, task2.title);
            assert_eq!(task1.done, task2.done);
        }
        assert_eq!(t1.next_id, t2.next_id);

        // don file tam
        std::fs::remove_file(&path).unwrap();
    }
}
