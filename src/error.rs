#[derive(Debug, PartialEq)]
pub enum TodoError {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hien_thi_loi() {
        assert_eq!(TodoError::NotFound(5).to_string(), "Không tìm thấy id: 5");
    }
}
