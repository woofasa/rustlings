// This is a quiz for the following sections:
// - Strings
// - Vecs
// - Move semantics
// - Modules
// - Enums
//
// Let's build a little machine in the form of a function. As input, we're going
// to give a list of strings and commands. These commands determine what action
// is going to be applied to the string. It can either be:
// - Uppercase the string
// - Trim the string
// - Append "bar" to the string a specified amount of times
//
// The exact form of this will be:
// - The input is going to be a Vector of 2-length tuples,
//   the first element is the string, the second one is the command.
// - The output element is going to be a vector of strings.

enum Command {
    Uppercase,
    Trim,
    Append(usize),
}

mod my_module {
    use super::Command;

    impl Command {}

    pub fn transformer(input: Vec<(String, Command)>) -> Vec<String> {
        let mut result: Vec<String> = Vec::with_capacity(input.len());
        for item in input {
            match item.1 {
                Command::Uppercase => result.push(uppercase(item.0)),
                Command::Trim => result.push(trim(item.0)),
                Command::Append(amount) => result.push(append(item.0, amount)),
            }
        }
        result
    }

    fn uppercase(input: String) -> String {
        input.to_uppercase()
    }

    fn trim(input: String) -> String {
        input.trim().to_string()
    }

    fn append(mut input: String, amount: usize) -> String {
        let append = "bar";
        input.reserve(amount * append.len());
        for _ in 0..amount {
            input.push_str(append);
        }
        input
    }
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    use super::Command;
    use crate::my_module;

    #[test]
    fn it_works() {
        let input = vec![
            ("hello".to_string(), Command::Uppercase),
            (" all roads lead to rome! ".to_string(), Command::Trim),
            ("foo".to_string(), Command::Append(1)),
            ("bar".to_string(), Command::Append(5)),
        ];
        let output = my_module::transformer(input);

        assert_eq!(
            output,
            [
                "HELLO",
                "all roads lead to rome!",
                "foobar",
                "barbarbarbarbarbar",
            ]
        );
    }
}
