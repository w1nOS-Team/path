use befli::{Colors::Green, Core, Value};
use colors_rs::{self, Color};
use sbew::{PATH, PathFn};
use std::fs;

fn main() {
    let mut fs = befli::new();
    let mut path = PATH::new();

    let key = fs
        .add("-key")
        .add_alias("-k")
        .set_bio("Set key")
        .set_value(1)
        .key();

    let val = fs
        .add("-val")
        .add_alias("-v")
        .set_bio("Set value")
        .set_value(1)
        .key();

    let rm = fs
        .add("-remove")
        .add_alias("-r")
        .set_bio("Remove from path")
        .key();

    if fs.args.len() == 1 {
        for i in &path.data {
            println!("{} - {}", i.0.green(), i.1.green().bold())
        }
        return;
    }

    fs.gen_help(Green);

    let k = match fs.parse(&key) {
        Ok(v) => v[0].clone(),
        Err(_) => {
            return;
        }
    };

    if fs.get_status(&key) && fs.get_status(&val) && !fs.get_status(&rm) {
        let v = match fs.parse(&val) {
            Ok(v) => {
                if fs::exists(&v[0]).unwrap() {
                    v[0].clone()
                } else {
                    return;
                }
            }
            Err(_) => {
                return;
            }
        };

        match path.add(&k, &v) {
            Ok(_) => println!("Added {}", k.green()),
            Err(e) => println!("{}", e),
        };
    } else if fs.get_status(&key) && fs.get_status(&rm) {
        match path.del(&k) {
            Ok(_) => println!("Deleted {}", k.green()),
            Err(e) => println!("{}", e),
        };
    }
}
