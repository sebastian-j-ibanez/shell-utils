//! Shell completions for the `flip` util.

fn main() {
    let subcommands = vec!["dark", "light", "theme"];
    let args: Vec<String> = std::env::args().collect();
    let word_being_completed = &args[2];
    let previous_subcommand = args.get(3);
    for subcommand in subcommands {
        // Autocomplete with theme names if previous word is "theme"
        if previous_subcommand.is_some_and(|s| s == "theme") {
            let themes = get_themes();
            for theme in themes.into_iter() {
                if theme.starts_with(word_being_completed) {
                    println!("{}", theme);
                }
            }
        } else if subcommand.starts_with(word_being_completed) {
            println!("{}", subcommand);
        }
    }
}

fn get_themes() -> Vec<String> {
    let mut themes: Vec<String> = Vec::new();

    let ghostty_themes = get_file_names("/home/sebas/.config/ghostty/themes/");
    let helix_themes = get_file_names("/home/sebas/.config/helix/themes/");

    for theme in ghostty_themes {
        if helix_themes.contains(&theme) {
            themes.push(theme);
        }
    }

    themes
}

fn get_file_names(dir_path: &str) -> Vec<String> {
    let mut file_names: Vec<String> = Vec::new();

    let dir_entry_iter = std::fs::read_dir(dir_path)
        .expect(&format!("unable to collect iter over '{}'...", dir_path));

    for dir_entry_result in dir_entry_iter {
        match dir_entry_result {
            Ok(file) => {
                if file.file_type().unwrap().is_file() {
                    let file_name = match file.file_name().into_string() {
                        Ok(s) => s
                            .split('.')
                            .next()
                            .expect("got file name that started in '.', not valid")
                            .to_string(),
                        Err(e) => panic!("unable to convert OS string to String: {:?}", e),
                    };
                    file_names.push(file_name);
                }
            }
            Err(e) => panic!("something went wrong with {}", e),
        };
    }

    file_names
}
