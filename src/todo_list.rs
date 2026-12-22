use crate::error::TodoError;
use serde::{Deserialize, Serialize};
use std::io::{self, Write};

#[derive(Serialize, Deserialize)]
pub struct Task {
    id: u32,
    title: String,
    done: bool,
}

pub struct TodoList {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TodoList {
    //tạo TodoList rỗng, next_id bắt đầu từ 1
    pub fn new() -> Self {
        TodoList {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    // add a new tasks to the list
    pub fn add(&mut self, title: &str) -> u32 {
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
    pub fn complete(&mut self, id: u32) -> Result<(), TodoError> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))?;
        task.done = true;
        Ok(())
    }

    // delete a task by id
    pub fn delete(&mut self, id: u32) -> Result<(), TodoError> {
        let index = self
            .tasks
            .iter()
            .position(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))?;

        self.tasks.remove(index);

        Ok(())
    }

    // list all tasks
    pub fn list(&self) -> &[Task] {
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

    pub fn save(&self, path: &str) -> io::Result<()> {
        let json = serde_json::to_string_pretty(&self.tasks)?;
        std::fs::write(path, json)
    }

    pub fn load(&mut self, path: &str) -> io::Result<()> {
        if !std::path::Path::new(path).exists() {
            return Ok(());
        }
        let content = std::fs::read_to_string(path)?;
        self.tasks = serde_json::from_str(&content)?;
        self.next_id = self.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        Ok(())
    }

    // save tasks to a file
    pub fn save_file(&self, path: &str) -> io::Result<()> {
        let mut file = std::fs::File::create(path)?;
        for task in &self.tasks {
            writeln!(file, "{}|{}|{}", task.id, task.title, task.done)?;
        }
        Ok(())
    }

    // load tasks from a file
    pub fn load_file(&mut self, path: &str) -> io::Result<()> {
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
    pub fn edit(&mut self, id: u32, new_title: &str) -> Result<(), TodoError> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> String {
        std::env::temp_dir()
            .join(format!("todo_cli{name}.json"))
            .to_str()
            .unwrap()
            .to_string()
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
    fn id_khong_dung_lai_sau_khi_xoa() {
        let mut t = TodoList::new();
        let a = t.add("A");
        t.delete(a).unwrap();
        assert_eq!(t.add("B"), 2);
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
        assert!(content.contains(r#""title": "A""#));
        assert!(content.contains(r#""title": "B""#));
        assert!(content.contains(r#""done": true"#));
        // don file tam
        std::fs::remove_file(&path).unwrap();
    }

    // Test load:  tự tạo file bằng tay, rồi gọi load và kiểm tra danh sách.
    #[test]
    fn load_doc_dung_noi_dung() {
        let path = temp_path("load");
        let json = r#"[
    {"id": 1, "title": "A", "done": false},
    {"id": 2, "title": "B", "done": true}
]"#;
        std::fs::write(&path, json).unwrap();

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
    fn edit_doi_ten_task() {
        let mut t = TodoList::new();
        let id = t.add("Cũ");
        assert!(t.edit(id, "Mới").is_ok());
        assert_eq!(t.list()[0].title, "Mới");
        assert_eq!(t.edit(99, "Lỗi"), Err(TodoError::NotFound(99)));
    }
}
