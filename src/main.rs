use std::{env, fs, io};

fn main() {
    let mut args = env::args().skip(1);

    let Some(command) = args.next() else {
        eprintln!(
            "No command was provided. Try list; add <task description>; remove <id>; completed <id>"
        );
        return;
    };

    let argument = args.next();

    let contents = match fs::read_to_string("tasks.txt") {
        Ok(c) => c,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            eprintln!("couldn't read tasks.txt: {e}");
            return;
        }
    };

    let count = contents.lines().count(); 

    match command.as_str() {
        "list" => {
            println!("Your tasks:");

            for (mut num, line) in contents.lines().enumerate() {
                num += 1;

                let Some((status, task)) = line.split_once('~') else {
                    eprintln!("skipping corrupt line: {line:?}");
                    continue;
                };

                let checked = if status == "t" { "x" } else { " " };

                println!("{num}. [{checked}] {task}");
            }
        }
        "add" => {
            let Some(argument) = argument else {
                eprintln!(
                    "No argument was provided. Try list; add <task description>; remove <id>; completed <id>"
                );
                return;
            };

            if argument.contains(['\n', '\r']) {
                eprintln!("task descriptions can't contain newlines");
                return;
            }

            let task = format!("f~{argument}");

            let contents = if count == 0 {
                task
            } else {
                format!("{contents}\n{task}")
            };

            fs::write("tasks.txt", contents).expect("Couldn't write to file tasks.txt");
        }
        "remove" => {
            let Some(argument) = argument else {
                eprintln!(
                    "No argument was provided. Try list; add <task description>; remove <id>; completed <id>"
                );
                return;
            };

            let Some(num) = parse_id(argument, count) else {
                eprintln!("argument is invalid task number");
                return;
            };

            let mut contents: Vec<&str> = contents.lines().collect();
            contents.remove(num - 1);

            let contents = contents.join("\n");

            fs::write("tasks.txt", contents).expect("Couldn't write to file tasks.txt");

            println!("Task {num} removed!");
        }
        "completed" => {
            let Some(argument) = argument else {
                eprintln!(
                    "No argument was provided. Try list; add <task description>; remove <id>; completed <id>"
                );
                return;
            };

            let Some(num) = parse_id(argument, count) else {
                eprintln!("argument is invalid task number");
                return;
            };

            let mut tasks = Vec::new();

            for (i, line) in contents.lines().enumerate() {
                if i == num - 1 {
                    let Some((_, desc)) = line.split_once('~') else {
                        eprintln!("skipping corrupt line: {line:?}");
                        tasks.push(line.to_string()); // leave it untouched
                        continue;
                    };
                    tasks.push(format!("t~{desc}"));
                } else {
                    tasks.push(line.to_string());
                }
            }

            let contents = tasks.join("\n");

            fs::write("tasks.txt", contents).expect("Couldn't write to file tasks.txt");

            println!("Task {num} completed!");
        }
        other => eprintln!(
            "Unknown command '{other}' was provided. Try list; add <task description>; remove <id>; completed <id>"
        ),
    }
}

fn parse_id(arg: String, count: usize) -> Option<usize> {
    let Ok(num) = arg.parse::<usize>() else {
        return None;
    };

    if num > count || num == 0 {
        return None;
    }

    Some(num)
}
