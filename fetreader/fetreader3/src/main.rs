use std::env;
use quick_xml::events::Event;
use quick_xml::reader::Reader;

/// Stream XML from a file without loading it into memory.
fn main() {
    let args: Vec<String> = env::args().collect();
    let filepath = &args[1];
    let mut reader = Reader::from_file(filepath).unwrap();

    /*
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => println!("Tag: {}", e.name()),
            Ok(Event::Eof) => break,
            Err(_) => todo!(),
        }
        buf.clear();
    }
    */


    let mut count = 0;
    let mut txt = Vec::new();
    let mut buf = Vec::new();


    // The `Reader` does not implement `Iterator` because it outputs borrowed data (`Cow`s)
    loop {
        // NOTE: this is the generic case when we don't know about the input BufRead.
        // when the input is a &str or a &[u8], we don't actually need to use another
        // buffer, we could directly call `reader.read_event()`
        match reader.read_event_into(&mut buf) {
            Err(e) => panic!("Error at position {}: {:?}", reader.error_position(), e),
            // exits the loop when reaching end of file
            Ok(Event::Eof) => break,

            Ok(Event::Start(e)) => {
                //println!("+++ {}", e.name().as_ref());
                match e.name().as_ref() {
                    "fet" => println!("attributes values: {:?}",
                        e.attributes()),
                        //e.attributes().map(|a| a.unwrap().value)
                        //.collect::<Vec<_>>()),
                    "tag2" => count += 1,
                    _ => (),
                }
            }
            Ok(Event::Text(e)) => txt.push(e.into_inner().into_owned()),

            // There are several other `Event`s we do not consider here
            _ => (),
        }
        // if we don't keep a borrow elsewhere, we can clear the buffer to keep memory usage low
        buf.clear();
    }




}

