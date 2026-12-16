//! Words that cases have had two names for. The program works with the new ones, and answers a case in
//! the words that the case has itself.
//!
//! Rules: specs/05-columns.md, "Case words".

/// The new word and the old one.
const RENAMED: [(&str, &str); 4] = [
    ("shot_done", "idle_d"),
    ("standing_alt", "standing_b"),
    ("land_gentle", "land_chute"),
    (RENAMED_COLUMN, "backflip"),
];

/// Every case has this column, so its name shows which words the case uses.
const RENAMED_COLUMN: &str = "double_back_jump";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Words {
    Old,
    New,
}

impl Words {
    pub fn of_columns(columns: &[String]) -> Words {
        if columns.iter().any(|column| column.ends_with(RENAMED_COLUMN)) {
            Words::New
        } else {
            Words::Old
        }
    }

    /// A value or a column name of the program, as the case would write it.
    pub fn write(self, text: &str) -> String {
        match self {
            Words::Old => replaced(text, |(new, old)| (new, old)),
            Words::New => text.to_string(),
        }
    }
}

/// A value or a column name in the new words, whichever it was written in.
pub fn read(text: &str) -> String {
    replaced(text, |(new, old)| (old, new))
}

/// A column name may have the prefix of its character before the word.
fn replaced(
    text: &str,
    direction: fn((&'static str, &'static str)) -> (&'static str, &'static str),
) -> String {
    RENAMED
        .into_iter()
        .map(direction)
        .find_map(|(from, to)| {
            let prefix = text.strip_suffix(from)?;
            (prefix.is_empty() || prefix.ends_with('_')).then(|| format!("{prefix}{to}"))
        })
        .unwrap_or_else(|| text.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_words_are_read_and_each_case_gets_its_own_back() {
        for (new, old) in RENAMED {
            assert_eq!((read(old).as_str(), read(new).as_str()), (new, new));
            assert_eq!(
                (Words::Old.write(new).as_str(), Words::New.write(new).as_str()),
                (old, new)
            );
        }
        assert_eq!(read("c1_backflip"), "c1_double_back_jump");
        assert_eq!(Words::Old.write("c1_double_back_jump"), "c1_backflip");
        for other in ["standing", "land_short", "65536", "-"] {
            assert_eq!((read(other).as_str(), Words::Old.write(other).as_str()), (other, other));
        }
    }

    #[test]
    fn the_column_names_show_which_words_a_case_uses() {
        let words_of = |columns: &str| {
            Words::of_columns(&columns.split(' ').map(String::from).collect::<Vec<_>>())
        };
        assert_eq!(words_of("frame jump_kind backflip"), Words::Old);
        assert_eq!(words_of("frame jump_kind double_back_jump"), Words::New);
        assert_eq!(words_of("frame c0_double_back_jump"), Words::New);
    }
}
