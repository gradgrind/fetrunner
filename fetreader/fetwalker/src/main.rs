use std::env;
//use std::fs;
use std::{fs::File, io::Write};
use walkdir::WalkDir;

fn main() {
    let args: Vec<String> = env::args().collect();
    let start = &args[1];
    genparser(start);

}

use quick_xml::reader::Reader;
//use serde::{Deserialize, Serialize};
use xml_schema_generator::{extend_struct, into_struct, Element, Options};

fn genparser(dirpath: &str) {
    println!("ROOT: {}", dirpath);

    let mut first = true;
    let mut root = Element::new(String::new(), vec![]);
    // WalkDir::new accepts any type that implements AsRef<Path>.
    // This includes &str, String, PathBuf, and &Path.
    for entry in WalkDir::new(dirpath) {
        // Each entry is a Result<DirEntry, Error>.
        // Unwrapping here is acceptable for a quick script,
        // but production code should handle errors gracefully.
        let entry = entry.unwrap();
        let fpath = entry.path();
        // path() returns a borrowed &Path tied to the entry's lifetime.
        //println!("??? {:?}", fpath);
        if let Some(ext) = fpath.extension() && ext == "fet" {
            println!("{:?}", fpath);

            if first {
                first = false;
                // create struct from first XML
                let mut xml1 = Reader::from_file(fpath).unwrap();
                root = match into_struct(&mut xml1) {
                    Ok(root) => root,
                    Err(_) => panic!("expected to successfully parse into struct"),
                };
            } else {
                // create struct with structure from next XML
                let mut xml2 = Reader::from_file(fpath).unwrap();
                root = match extend_struct(&mut xml2, root) {
                    Ok(root) => root,
                    Err(_) => panic!("expected to successfully parse second xml into struct"),
                };
            }
        }

    }

    let struct_as_string = root.to_serde_struct(&Options::quick_xml_de());
    //println!("{struct_as_string}");
    //fs::write("fet_structure.rs", struct_as_string).unwrap();

    // Create or open a file
    let ofile = "fet_structure.rs";
    let mut file = File::create(ofile).unwrap();
    // Write to the file
    file.write_all("use serde::{Deserialize, Serialize};\n\n".as_bytes()).unwrap();
    file.write_all(struct_as_string.as_bytes()).unwrap();
}
