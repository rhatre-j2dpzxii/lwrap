use crate::error::WrapError;

pub const MAX_WIDTH: usize = 4096;

pub fn wrap_text(input: &str, width: usize) -> Result<String, WrapError> {
    validate_width(width)?;
    let mut output = String::with_capacity(input.len());
    for (index, line) in input.split('\n').enumerate() {
        if index > 0 {
            output.push('\n');
        }
        output.push_str(&wrap_line(line, width)?);
    }
    Ok(output)
}

pub fn wrap_line(line: &str, width: usize) -> Result<String, WrapError> {
    validate_width(width)?;
    let (indent, content) = split_indent(line);
    if content.is_empty() {
        return Ok(line.to_string());
    }
    let indent_width = indent.chars().count();
    if indent_width >= width {
        return Ok(line.to_string());
    }
    let effective_width = width - indent_width;
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut current_width = 0usize;
    for word in content.split_whitespace() {
        let word_width = word.chars().count();
        if current.is_empty() {
            current.push_str(word);
            current_width = word_width;
        } else if current_width + 1 + word_width <= effective_width {
            current.push(' ');
            current.push_str(word);
            current_width += 1 + word_width;
        } else {
            lines.push(std::mem::take(&mut current));
            current.push_str(word);
            current_width = word_width;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    let mut result = String::new();
    for (index, segment) in lines.iter().enumerate() {
        if index > 0 {
            result.push('\n');
        }
        result.push_str(indent);
        result.push_str(segment);
    }
    Ok(result)
}

fn validate_width(width: usize) -> Result<(), WrapError> {
    if width == 0 {
        return Err(WrapError::EmptyWidth);
    }
    if width > MAX_WIDTH {
        return Err(WrapError::WidthTooLarge { actual: width, max: MAX_WIDTH });
    }
    Ok(())
}

fn split_indent(line: &str) -> (&str, &str) {
    let end = line
        .find(|character: char| character != ' ' && character != '\t')
        .unwrap_or(line.len());
    (&line[..end], &line[end..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_a_sentence_at_spaces() {
        let wrapped = wrap_text("alpha beta gamma", 10).unwrap();
        assert_eq!(wrapped, "alpha beta\ngamma");
    }

    #[test]
    fn keeps_a_long_word_intact() {
        let wrapped = wrap_text("abcdefgh ij", 5).unwrap();
        assert_eq!(wrapped, "abcdefgh\nij");
    }

    #[test]
    fn preserves_blank_lines() {
        let wrapped = wrap_text("one\n\ntwo", 20).unwrap();
        assert_eq!(wrapped, "one\n\ntwo");
    }

    #[test]
    fn preserves_leading_indentation() {
        let wrapped = wrap_text("  alpha beta gamma", 12).unwrap();
        assert_eq!(wrapped, "  alpha beta\n  gamma");
    }

    #[test]
    fn preserves_trailing_newline() {
        let wrapped = wrap_text("alpha beta\n", 20).unwrap();
        assert_eq!(wrapped, "alpha beta\n");
    }

    #[test]
    fn wraps_an_indented_comment() {
        let wrapped = wrap_text("  # IdentityFile ~/.ssh/id_ed25519", 24).unwrap();
        assert_eq!(wrapped, "  # IdentityFile\n  ~/.ssh/id_ed25519");
    }

    #[test]
    fn rejects_zero_width() {
        assert!(matches!(wrap_text("text", 0), Err(WrapError::EmptyWidth)));
    }
}
