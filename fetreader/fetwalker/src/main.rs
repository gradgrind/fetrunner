use std::env;
//use std::{fs::File, io::BufReader, io::Write};
use walkdir::WalkDir;

fn main() {
    let args: Vec<String> = env::args().collect();
    let start = &args[1];
    genparser(start);

}

use quick_xml::reader::Reader;
//use serde::{Deserialize, Serialize};
use xml_schema_generator::{extend_struct, into_struct, Element, Options};

/*
const XML1: &str = "\
<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<library name=\"Evergreen Books &amp; Beyond\">
  <book>
    <title>To Kill a Mockingbird</title>
    <author>Harper Lee</author>
    <publication_year>1960</publication_year>
  </book>
</library>
";

const XML2: &str = "\
<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<library name=\"Evergreen Books &amp; Beyond\">  
  <book>
    <title>One Hundred Years of Solitude</title>
    <author>Gabriel Garcia Marquez</author>
  </book>
  
  <book>
    <title>1984</title>
    <author>George Orwell</author>
    <genre>Dystopian Fiction</genre>
    <publication_year>1949</publication_year>
  </book>
</library>
";

#[derive(Serialize, Deserialize)]
pub struct Library {
    #[serde(rename = "@name")]
    pub name: String,
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub book: Vec<Book>,
}

#[derive(Serialize, Deserialize)]
pub struct Book {
    pub title: String,
    pub author: String,
    pub publication_year: Option<String>,
    pub genre: Option<String>,
    #[serde(rename = "$text")]
    pub text: Option<String>,
}
*/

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
    println!("{struct_as_string}"); // this prints the struct Library and Book as listed above

/*
    // create struct from first XML
    let mut xml1 = Reader::from_file(fpath).unwrap();
    let root = match into_struct(&mut xml1) {
        Ok(root) => root,
        Err(_) => panic!("expected to successfully parse into struct"),
    };

    // create struct with structure from second XML
    let root = match extend_struct(&mut Reader::from_str(XML2), root) {
        Ok(root) => root,
        Err(_) => panic!("expected to successfully parse second xml into struct"),
    };

    let struct_as_string = root.to_serde_struct(&Options::quick_xml_de());
    println!("{struct_as_string}"); // this prints the struct Library and Book as listed above

    // parse XML into generated struct
    let library: Library = quick_xml::de::from_str(XML1).unwrap();
    assert_eq!(1, library.book.len());

    let library: Library = quick_xml::de::from_str(XML2).unwrap();
    assert_eq!(2, library.book.len());
*/
}
