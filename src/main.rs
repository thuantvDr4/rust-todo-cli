struct Todo {
    id: u32,
    title: String,
    done: bool,
}



struct TodoList {
    todos: Vec<Todo>,
    next_id:u32
}


fn add(todos: &mut Vec<Todo>, title: &str) {
    let next_id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    let todo = Todo {
        id: next_id,
        title: title.to_string(),
        done: false,
    };
    todos.push(todo);
}

fn list(todos: &[Todo]) {
    for todo in todos {
        println!(
            "{}: {} [{}]",
            todo.id,
            todo.title,
            if todo.done { "X" } else { "" }
        );
    }
}

fn complete(todos: &mut [Todo], id: u32) -> Result<(), String> {
    let todo = todos
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or(format!("Không tìm thấy id: {id}"))?;
    todo.done = true;
    Ok(())
}

fn delete(todos: &mut Vec<Todo>, id: u32) -> Result<(), String> {
    let index = todos
        .iter()
        .position(|t| t.id == id)
        .ok_or(format!("Không tìm thấy id: {id}"))?;

    todos.remove(index);
    Ok(())
}

fn main() {
    let mut todos: Vec<Todo> = Vec::new();

    // add some todos
    add(&mut todos, "Buy milk");
    add(&mut todos, "Buy bread");
    add(&mut todos, "Buy eggs");
    add(&mut todos, "Do exercise");

    // list todos
    list(&todos);

    // complete a todo
    if let Err(e) = complete(&mut todos, 2) {
        println!("Lỗi: {e}");
    }

    if let Err(e) = complete(&mut todos, 33) {
        println!("Lỗi: {e}");
    }

    // list todos
    list(&todos);

    // delete a todo
    
    if let Err(e) = delete(&mut todos, 35) {
        println!("Lỗi: {e}");
    }

    //list todos
    list(&todos);

    println!("-----END");
}
