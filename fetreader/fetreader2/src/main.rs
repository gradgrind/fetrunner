use std::env;
use std::{fs::File, io::BufReader, io::Write};
//use std::path::Path;
//use quick_xml::events::Event;
//use quick_xml::reader::Reader;
use serde::{Deserialize, Serialize};
use quick_xml::se::Serializer;

use crate::fet_structure::Fet;

const XML_HEADER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
"#;

pub mod fet_structure;

fn main() {
    // [from docs] If the executable was invoked through a symbolic link, some
    // platforms will return the path of the symbolic link and other platforms
    // will return the path of the symbolic link’s target.
    let this_exe = env::current_exe().unwrap();
    let cwd = this_exe.parent().unwrap().parent().unwrap().parent().unwrap()
        .join("_test");
    //println!("cwd: {:?}", cwd);
    let ifile = cwd.join("test01.fet");
    println!("Reading: {:?}", ifile);

    let file = File::open(ifile).unwrap();
    let reader = BufReader::new(file);
    let fetin: Fet = quick_xml::de::from_reader(reader).unwrap();
    //println!("{:?}", fetin);

    let mut output = String::new();
    let mut serializer = Serializer::new(&mut output);
    serializer.expand_empty_elements(true);
    //.empty_element_handling(EmptyElementHandling::Expanded);
    serializer.indent(' ', 2);
    fetin.serialize(serializer).unwrap();

    //println!("{}", output);
    println!("Day 0: {}", fetin.days_list.day[0].name);

    // Create or open a file
    let ofile = cwd.join("out1.fet");
    let mut file = File::create(ofile).unwrap();
    // Write to the file
    file.write_all(XML_HEADER.as_bytes()).unwrap();
    file.write_all(output.as_bytes()).unwrap();
}

