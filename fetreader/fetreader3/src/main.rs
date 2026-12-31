use std::env;
use std::io::{self, BufRead, Read};
use std::fs::File;
use quick_xml::XmlVersion;
use quick_xml::events::Event;
use quick_xml::reader::Reader;

use quick_xml::events::{BytesEnd, BytesStart, BytesText, BytesDecl};
use quick_xml::Writer;
use std::io::{BufWriter, Write};

enum NodeData {
    Empty,
    Text(String),
    Subnodes(Vec<Node>),
}

struct Node {
    tag: String,
    data: NodeData,
}

/* A FET XML file has a fairly simple structure, but there are one or two points which
   need to be considered:
    - only one element has an attribute: the top-level "fet" element with attribute "version";
    - there are only text elements and "parent" elements (the latter containing no text
      except whitespace);
    - an empty text element is indistinguishable from an empty parent element;
    - there is at least one text element which can consist purely of a space character
      (the "Separator" element);
    - there may be comments.
 */

fn main() {
    let args: Vec<String> = env::args().collect();
    let filepath = &args[1];

    // Use code from quick-xml: examples/line_numbers.rs

    // Any `Read` works here, for example a `std::fs::File`
    //let mut reader = Reader::from_reader(LineCounter::new(XML.as_bytes()));
    let file = match File::open(&filepath) {
        Err(why) => panic!("couldn't open {}: {}", filepath, why),
        Ok(file) => file,
    };
    let mut reader = Reader::from_reader(LineCounter::new(file));

    let mut stack: Vec<Node> = Vec::new();
    let mut buf: Vec<u8> = Vec::new();
    let mut fet_version: String = "".to_string();
   
    // Track the XML version declared in the `<?xml?>` header. It affects attribute value
    // normalization and other parsing behavior.
    let xml_version = XmlVersion::Implicit1_0;
    let error = 'outer: loop {
        // Line where the next event starts
        let line = reader.get_ref().line();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                //println!("+++ {}", e.name().as_ref());
                
                // Attributes are parsed lazily. Iterate them and decode the one
                // we want. `normalized_value` unescapes entities (`&amp;` -> `&`)
                // and applies the whitespace normalization the XML spec requires
                // for attribute values.
                // ONlY the "fet" element should have an attribute, "version".
                for attr in e.attributes() {
                    let attr = attr.unwrap();
                    if attr.key.as_ref() == "version" && e.name().as_ref() == "fet" {
                        fet_version = attr.normalized_value(xml_version).unwrap().to_string();
                    } else {
                        let v = attr.normalized_value(xml_version).unwrap();
                        println!("Error at line {}, unexpected attribute: {}={v}", line, attr.key.as_ref());
                        //TODO: stop here?
                        break 'outer line;
                    }
                }

                // At start of element, just collect the contents, the processing will be
                // done at the end of the element.
                stack.push(Node{tag: e.name().as_ref().to_string(), data: NodeData::Empty});

                //TODO? Actually, it might be helpful to map element names to integers?
            },

            Ok(Event::Empty(e)) => {
                //TODO?: <element />
                println!("### {}", e.as_ref());
            },
            
            Ok(Event::End(e)) => {
                let name = e.name().as_ref().to_string();
                println!("--- {name}");

                // Add to parent node.
                let i = stack.len() - 1;
                if i != 0 && let Some(nd0) = stack.pop() {
                    let nda = &mut stack[i - 1];
                    match &mut nda.data {
                        NodeData::Empty => nda.data = NodeData::Subnodes(vec![nd0]),
                        NodeData::Text(t) => {
                            if ! t.trim().is_empty() {
                                println!("Error at line {}, node {} has text ({}) AND subnode ({})",
                                    line, nda.tag, t, nd0.tag);
                                //TODO: stop here?
                                break line;
                            }
                        }
                        NodeData::Subnodes(nn) => {
                            nn.push(nd0);
                        },
                    }
                    
                }
            },

            Ok(Event::Text(e)) => {
                //TODO: Accumulate text ...
                
                println!("  ** {}", e.as_ref());
                if ! e.trim().is_empty() || e.as_ref() == " " {
                    // Ignore text with only whitespace EXCEPT if is a single space character,
                    // so that Separator can be a single space character.
                    //TODO: Check this is a Separator element?
                    let i = stack.len() - 1;
                    let nda = &mut stack[i];
                    if let NodeData::Empty = nda.data {
                        nda.data = NodeData::Text(e.to_string());
                    } else if let NodeData::Text(t) = &nda.data {
                        let tt = t.to_owned() + e.as_ref();
                        nda.data = NodeData::Text(tt);
                    } else {
                        println!("Error at line {}, unexpected text: {}", line, e.as_ref());
                        //TODO: stop here?
                        break line;
                    }
                }
            },

            Ok(Event::GeneralRef(e)) => {
                //TODO: add to text ...
                let t: String = 
                
                if let Some(ch) = e.resolve_char_ref().unwrap() {
                    ch.to_string()
                    //println!("  !!CHAR {ch}");
                } else {
                    //let name = e.decode()?;
                    if let Some(value) = quick_xml::escape::resolve_predefined_entity(e.as_ref()) {
                        value.to_string()
                        //println!("  !!E {value}");
                    } else {
                        println!("Error at line {}, invalid entity: {}", line, e.as_ref());
                        break line;
                    }
                };

                println!("  ** {}", &t);
                
                let i = stack.len() - 1;
                let nda = &mut stack[i];
                if let NodeData::Empty = nda.data {
                    nda.data = NodeData::Text(t);
                } else if let NodeData::Text(t0) = &nda.data {
                    let t1 = t0.to_owned() + &t;
                    nda.data = NodeData::Text(t1);
                } else {
                    println!("Error at line {}, unexpected entity: {}", line, t);
                    //TODO: stop here?
                    break line;
                }

                // General reference &entity; in the textual data. Can be either an entity reference, or a character reference.
            },

            Ok(Event::Comment(e)) => {
                println!("Comment: {}", e.as_ref());
                //NodeData::Comment(e.to_string());
            },

            Ok(Event::Eof) => { println!("EOF"); break line; },

            Ok(Event::Decl(e)) => {
                //TODO: Check at beginning!
                //TODO
                println!("XML {}", e.as_ref());
            },
            
            Ok(_) => {},
            /* Ignore these:

                CData(BytesCData<'i>)
                - Unescaped character data stored in <![CDATA[...]]>.

                PI(BytesPI<'i>)
                - Processing instruction <?...?>.

                DocType(BytesText<'i>)
                - Document type definition data (DTD) stored in <!DOCTYPE ...>.
            */

            Err(e) => {
                println!("Error at line {}: {}", line, e);
                break line;
            }
        }
        buf.clear();
    };
    println!("LINE: {}", error);

    // ****************************************

    write(&stack, &fet_version);
}

/// A buffered reader that counts lines in the data consumed from it.
struct LineCounter<R> {
    inner: R,
    buf: Box<[u8]>,
    /// Start of the not yet consumed data in `buf`
    pos: usize,
    /// End of the valid data in `buf`
    filled: usize,
    /// Number of the line (starting from 1) of the next byte to be consumed
    line: usize,
}

impl<R: Read> LineCounter<R> {
    fn new(inner: R) -> Self {
        Self {
            inner,
            buf: vec![0; 8 * 1024].into_boxed_slice(),
            pos: 0,
            filled: 0,
            line: 1,
        }
    }

    fn line(&self) -> usize {
        self.line
    }
}

impl<R: Read> Read for LineCounter<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let available = self.fill_buf()?;
        let len = available.len().min(out.len());
        out[..len].copy_from_slice(&available[..len]);
        self.consume(len);
        Ok(len)
    }
}

impl<R: Read> BufRead for LineCounter<R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.pos >= self.filled {
            self.filled = self.inner.read(&mut self.buf)?;
            self.pos = 0;
        }
        Ok(&self.buf[self.pos..self.filled])
    }

    fn consume(&mut self, amt: usize) {
        let end = (self.pos + amt).min(self.filled);
        self.line += memchr::memchr_iter(b'\n', &self.buf[self.pos..end]).count();
        self.pos = end;
    }
}

//TODO ...
/* fet version
let mut element = BytesStart::new("product");
element.push_attribute(("id", "3"));
writer.write_event(Event::Start(element))?;
*/

fn write(stack: &Vec<Node>, fet_version: &str) {
    if fet_version.is_empty() {
        println!("Error: no fet version in source");
        return;
    }

    let file = BufWriter::new(File::create("_out.fet").unwrap());
    let mut writer = Writer::new_with_indent(file, ' ', 2);
    writer.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None))).unwrap();
    
    let rootnode = &stack[0];
    if rootnode.tag != "fet" {
        println!("Error: root node must be \"fet\"");
        return;
    }
    let mut element = BytesStart::new("fet");
    element.push_attribute(("version", fet_version));
    writer.write_event(Event::Start(element)).unwrap();
    
    if let NodeData::Subnodes(nd) = &rootnode.data {
        for n in nd {
            write_node(&mut writer, n);
        }
        writer.write_event(Event::End(BytesEnd::new("fet"))).unwrap();
        writer.into_inner().flush().unwrap();
    } else {
        println!("Error: root node (\"fet\") has no subnodes");
    }
}

fn write_node(writer: &mut Writer<BufWriter<File>>, node: &Node) {
    match &node.data {
        NodeData::Empty => {
            writer.create_element(&node.tag)
                .write_text_content(BytesText::new("")).unwrap();
        },
        
        NodeData::Text(t) => {
            writer.create_element(&node.tag)
                .write_text_content(BytesText::new(&t)).unwrap();
        },

        NodeData::Subnodes(s) => {
            writer.write_event(Event::Start(BytesStart::new(node.tag.as_str()))).unwrap();
            for n in s {
                write_node(writer, n);
            }
            writer.write_event(Event::End(BytesEnd::new(node.tag.as_str()))).unwrap();
        },
    }
}

/*

use quick_xml::{
    events::{BytesEnd, BytesStart, BytesText, Event},
    Writer,
};
use std::io::Cursor;

struct Node {
    name: String,
    text: Option<String>,
    children: Vec<Node>,
}

fn write_node(
    writer: &mut Writer<Cursor<Vec<u8>>>,
    node: &Node,
) -> Result<(), quick_xml::Error> {
    writer.write_event(Event::Start(BytesStart::new(node.name.as_str())))?;

    if let Some(text) = &node.text {
        writer.write_event(Event::Text(BytesText::new(text)))?;
    }

    for child in &node.children {
        write_node(writer, child)?;
    }

    writer.write_event(Event::End(BytesEnd::new(node.name.as_str())))?;
    Ok(())
}

Create a Writer, call write_node on the root, then retrieve the output with
    writer.into_inner().into_inner().
Use a writer backed by a file or buffered file when writing to disk.
*/