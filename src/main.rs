use std::{
    env, fs,
    io::{self, Read},
};

const RESET_COLOR: &str = "\x1b[0m";
const GREEN_COLOR: &str = "\x1b[32m";
const GREEN_BG_COLOR: &str = "\x1b[42;30m";
const RED_COLOR: &str = "\x1b[31m";
const RED_BG_COLOR: &str = "\x1b[41;30m";

fn read_entire_file(file: &mut fs::File) -> io::Result<String> {
    let len = file.metadata()?.len();
    let mut buf = String::with_capacity(len as usize);
    file.read_to_string(&mut buf)?;
    Ok(buf)
}

fn line_mode(src: String, target: String) -> io::Result<()> {
    let mut src_file = fs::File::open(src).expect("source file exists required");
    let mut target_file = fs::File::open(target).expect("target file exists required");

    let src_text = read_entire_file(&mut src_file)?;
    let target_text = read_entire_file(&mut target_file)?;

    let src_lines = src_text.split_terminator('\n').collect::<Vec<&str>>();
    let target_lines = target_text.split_terminator('\n').collect::<Vec<&str>>();

    let diff = myers::linear_diff(&src_lines, &target_lines);

    let padding = if diff.len() < 10 {
        1
    } else {
        (diff.len()).ilog10() as usize + 1
    };

    for (i, script) in diff.iter().enumerate() {
        match script {
            myers::Op::Equal(line) => {
                println!("{RESET_COLOR}  {:>padding$}| {line}", i + 1);
            }
            myers::Op::Insert(line) => {
                println!(
                    "{GREEN_COLOR}+ {:>padding$}| {GREEN_BG_COLOR}{line}{RESET_COLOR}",
                    i + 1
                );
            }
            myers::Op::Delete(line) => {
                println!(
                    "{RED_COLOR}- {:>padding$}| {RED_BG_COLOR}{line}{RESET_COLOR}",
                    i + 1
                );
            }
        }
    }

    Ok(())
}

fn main() -> io::Result<()> {
    let mut args = env::args();
    args.next();

    let src = args.next().expect("source file required");
    let target = args.next().expect("target file required");

    line_mode(src, target)
}
