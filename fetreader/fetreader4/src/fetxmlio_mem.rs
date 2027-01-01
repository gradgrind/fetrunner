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

use sysinfo::{get_current_pid, System};

use std::io::{self, BufRead, Read, BufWriter, Write};
use std::fs::File;
use quick_xml::XmlVersion;
use quick_xml::events::{Event, BytesComment, BytesEnd, BytesStart, BytesText, BytesDecl};
use quick_xml::reader::Reader;
use quick_xml::writer::Writer;

enum NodeData {
    Empty,
    Text(String),
    Subnodes(Vec<Node>),
}

struct Node {
    // A Node with no tag is used to represent a comment, and data is the comment text.
    // Comments in text nodes are ignored.
    tag: String,
    data: NodeData,
}

pub struct FetNode {
    version: String,
    nodes: Vec<Node>,
}

pub fn read(filepath: &str) -> Result<FetNode, String> {

    // Use code from quick-xml: examples/line_numbers.rs

    // Any `Read` works here, for example a `std::fs::File`
    //let mut reader = Reader::from_reader(LineCounter::new(XML.as_bytes()));
    let file = match File::open(&filepath) {
        Err(why) => {
            return Err(format!("File Error, couldn't open {}: {}", filepath, why));
        },
        Ok(file) => file,
    };
    let mut reader = Reader::from_reader(LineCounter::new(file));

    let mut stack: Vec<Node> = Vec::new();
    let mut buf: Vec<u8> = Vec::new();
    let mut rootnode =  Node{tag: "".to_string(), data: NodeData::Empty};
    let mut fet_version: String = "".to_string();
   
    // The XML version affects attribute value normalization and other parsing behavior.
    let xml_version = XmlVersion::Implicit1_0;
    loop {
        // Line where the next event starts
        let line = reader.get_ref().line();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                if !rootnode.tag.is_empty() {
                    return Err(format!("Error at line {}, new root node", line));
                }

                if e.name().as_ref().is_empty() {
                    return Err(format!("Error at line {}, unnamed element", line));
                }
                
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
                        return Err(format!(
                            "Error at line {}, unexpected attribute: {}={v}",
                            line, attr.key.as_ref()));
                    }
                }

                // At start of element, just collect the contents, the processing will be
                // done at the end of the element.
                stack.push(Node{tag: e.name().as_ref().to_string(), data: NodeData::Empty});

                //TODO? Actually, it might be helpful to map element names to integers?
            },

            Ok(Event::Empty(e)) => {
                // <element />, combined start and end ...
                if e.name().as_ref().is_empty() {
                    return Err(format!("Error at line {}, unnamed empty element", line));
                }

                let i = stack.len();
                if i != 0 {
                    let nd0 = Node{tag: e.name().as_ref().to_string(), data: NodeData::Empty};
                    let nda = &mut stack[i - 1];
                    match &mut nda.data {
                        NodeData::Empty => nda.data = NodeData::Subnodes(vec![nd0]),
                        NodeData::Text(t) => {
                            if ! t.trim().is_empty() {
                                return Err(format!(
                                    "Error at line {}, node {} has text ({}) AND subnode ({})",
                                    line, nda.tag, t, nd0.tag));
                            }
                        }
                        NodeData::Subnodes(nn) => {
                            nn.push(nd0);
                        },
                    }
                } else {
                    return Err(format!("Error at line {}, empty element as root", line));
                }
            },
            
            Ok(Event::End(_e)) => {                // Add to parent node, if there is one.
                let i = stack.len() - 1;
                if i > 0 {
                    let nd0 = stack.pop().unwrap();
                    let nda = &mut stack[i - 1];
                    match &mut nda.data {
                        NodeData::Empty => nda.data = NodeData::Subnodes(vec![nd0]),
                        NodeData::Text(t) => {
                            if ! t.trim().is_empty() {
                                return Err(format!(
                                    "Error at line {}, node {} has text ({}) AND subnode ({})",
                                    line, nda.tag, t, nd0.tag));
                            }
                        }
                        NodeData::Subnodes(nn) => {
                            nn.push(nd0);
                        },
                    }
                } else {
                    // root node
                    if let Some(nd0) = stack.pop() {
                        if rootnode.tag.is_empty() {
                            rootnode = nd0;
                            continue;
                        }
                        //TODO
                    }
                    //TODO
                    println!("Error at line {}, invalid XML", line);
                    println!("rootnode: {}", rootnode.tag);
                    //TODO: stop here?
                    break line;
                }
            },

            Ok(Event::Text(e)) => {
                // Accumulate text ...
                if ! e.trim().is_empty() || e.as_ref() == " " {
                    // Ignore text with only whitespace EXCEPT if it is a single space character,
                    // so that Separator can be a single space character.
                    //TODO: Check this is a Separator element?
                    let i = stack.len();
                    if i == 0 {
                        return Err(format!(
                            "Error at line {}, unexpected text: {}", line, e.as_ref()));
                    }
                    let nda = &mut stack[i - 1];
                    match &nda.data {
                        NodeData::Empty => {
                            nda.data = NodeData::Text(e.to_string());
                        },
                        NodeData::Text(t) => {
                            let tt = t.to_owned() + e.as_ref();
                            nda.data = NodeData::Text(tt);
                        },
                        _ => {
                            return Err(format!(
                                "Error at line {}, text instead of subnode: {}",
                                line, e.as_ref()));
                        }
                    }
                }
            },

            Ok(Event::GeneralRef(e)) => {
                let i = stack.len();
                if i == 0 {
                    return Err(format!(
                        "Error at line {}, unexpected entity: {}", line, e.as_ref()));
                }
                // Add to text ...
                let t: String = if let Some(ch) = e.resolve_char_ref().unwrap() {
                    ch.to_string()
                } else {
                    if let Some(value) = quick_xml::escape::resolve_predefined_entity(e.as_ref()) {
                        value.to_string()
                    } else {
                        return Err(format!(
                            "Error at line {}, invalid entity: {}", line, e.as_ref()));
                    }
                };
                let nda = &mut stack[i - 1];
                match &nda.data {
                    NodeData::Empty => {
                        nda.data = NodeData::Text(t);
                    },
                    NodeData::Text(t0) => {
                        let t1 = t0.to_owned() + &t;
                        nda.data = NodeData::Text(t1);
                    },
                    _ => {
                        return Err(format!(
                            "Error at line {}, entity instead of subnode: {}", line, t));
                    }
                }
            },

            Ok(Event::Comment(e)) => {
                // Comments can occur in Subnodes. They may be "legal" somewhere else, but in
                // FET only this sort is used.
                let i = stack.len();
                if i != 0 {
                    let nda = &mut stack[i - 1];
                    let nd0 = Node{ tag: "".to_string(), data: NodeData::Text(e.to_string()) };
                    match &mut nda.data {
                        NodeData::Empty => {
                            nda.data = NodeData::Subnodes(vec![nd0]);
                        },
                        NodeData::Subnodes(nn) => {
                            nn.push(nd0);
                        },
                        _ => {} // drop any other comments
                    }
                }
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
                return Err(format!("Error at line {}: {}", line, e));
            }
        }
        buf.clear();
    };


    match get_current_pid() {
        Ok(pid) => {
            println!("current pid: {}", pid);
            if let Ok(s) = System::new_all()
                && let Some(process) = s.process(pid)
            {
                println!("{} {} bytes", process.memory(), process.virtual_memory());
            }
        }
        Err(e) => {
            println!("failed to get current pid: {}", e);
        }
    }
    


    if let NodeData::Subnodes(nn) = rootnode.data {
        if rootnode.tag != "fet" {
            return Err(format!("Error: root node must be \"fet\""));
        }
        if fet_version.is_empty() {
            return Err(format!("Error, no fet version in source"));
        }
        return Ok(FetNode{version: fet_version, nodes: nn});
    }
    return Err(format!("Error, invalid root node"))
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

pub fn write(fet: &FetNode) {
    let file = BufWriter::new(File::create("_out.fet").unwrap());
    let mut writer = Writer::new_with_indent(file, ' ', 2);
    writer.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None))).unwrap();
    let mut element = BytesStart::new("fet");
    let fv = &fet.version;
    element.push_attribute(("version", fv.as_str()));
    writer.write_event(Event::Start(element)).unwrap();
    for n in &fet.nodes {
        write_node(&mut writer, n);
    }
    writer.write_event(Event::End(BytesEnd::new("fet"))).unwrap();
    writer.into_inner().flush().unwrap();
}

fn write_node(writer: &mut Writer<BufWriter<File>>, node: &Node) {
    match &node.data {
        NodeData::Empty => {
            writer.create_element(&node.tag)
                .write_text_content(BytesText::new("")).unwrap();
        },
        
        NodeData::Text(t) => {
            if node.tag.is_empty() {
                // a comment
                writer.write_event(Event::Comment(BytesComment::new(t).unwrap())).unwrap();
            } else {
                writer.create_element(&node.tag)
                    .write_text_content(BytesText::new(&t)).unwrap();
            }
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
