use std::env;
use std::{fs::File, io::BufReader, io::Write};
//use std::path::Path;
//use quick_xml::events::Event;
//use quick_xml::reader::Reader;
use serde::{Deserialize, Serialize};
use quick_xml::se::Serializer;

const XML_HEADER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
"#;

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
    let fetin: fet = quick_xml::de::from_reader(reader).unwrap();
    //println!("{:?}", fetin);

    let mut output = String::new();
    let mut serializer = Serializer::new(&mut output);
    serializer.expand_empty_elements(true);
    //.empty_element_handling(EmptyElementHandling::Expanded);
    serializer.indent(' ', 2);
    fetin.serialize(serializer).unwrap();

    //println!("{}", output);
    println!("Day 0: {}", fetin.Days_List.Day[0].Name);

    // Create or open a file
    let ofile = cwd.join("out1.fet");
    let mut file = File::create(ofile).unwrap();
    // Write to the file
    file.write_all(XML_HEADER.as_bytes()).unwrap();
    file.write_all(output.as_bytes()).unwrap();
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct fet {
    // `@` marks an attribute rather than a child element.
    #[serde(rename = "@version")]
    version: String,
    Mode: String,
    Institution_Name: String,
    #[serde(default)]
    Comments: String,
    Days_List: Days_List,
    Hours_List: Hours_List,
    Subjects_List: Subjects_List,
    Activity_Tags_List: Activity_Tags_List,
    Teachers_List: Teachers_List,
    Students_List: Students_List,
    Activities_List: Activities_List,
    #[serde(default)]
    Buildings_List: Buildings_List,
    Rooms_List: Rooms_List,
    Time_Constraints_List: Constraint,
    Space_Constraints_List: Constraint,
    #[serde(default)]
    Timetable_Generation_Options_List: Timetable_Generation_Options_List,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Days_List {
    Number_of_Days: u32,
    Day: Vec<Day>,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Hours_List {
    Number_of_Hours: u32,
    Hour: Vec<Hour>,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Day {
    Name: String,
    Long_Name: String,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Hour {
    Name: String,
    Long_Name: String,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Subjects_List {
    #[serde(default)]
    Subject: Vec<Subject>,
}
#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Subject {
    Name: String,
    Long_Name: String,
    #[serde(default)]
    Code: String,
    #[serde(default)]
    Comments: String,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Activity_Tags_List {
    #[serde(default)]
    Activity_Tag: Vec<Activity_Tag>,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Activity_Tag {
    Name: String,
    Long_Name: String,
    #[serde(default)]
    Code: String,
    Printable: bool,
    #[serde(default)]
    Comments: String,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Teachers_List {
    #[serde(default)]
    Teacher: Vec<Teacher>,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Teacher {
    Name: String,
    Long_Name: String,
    #[serde(default)]
    Code: String,
    #[serde(default)]
    Target_Number_of_Hours: u32,
    #[serde(default)]
    Qualified_Subjects: Qualified_Subjects,
    #[serde(default)]
    Comments: String,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[derive(Default)]
struct Qualified_Subjects {
    #[serde(default)]
    Qualified_Subject: Vec<String>,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Students_List {
    #[serde(default)]
    Year: Vec<Year>,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Year {
    Name: String,
    Long_Name: String,
    #[serde(default)]
    Code: String,
    #[serde(default)]
	Number_of_Students: u32,
    #[serde(default)]
    Comments: String,
	// The information regarding categories, divisions of each category,
	// and separator is only used in the dialog to divide the year
	// automatically by categories.
    #[serde(default)]
	Number_of_Categories: u32,
    #[serde(default = "separator_default")]
	Separator: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    Category: Option<Vec<Category>>,
    #[serde(skip_serializing_if = "Option::is_none")]
	Group: Option<Vec<Group>>,
}

fn separator_default() -> String {
    String::from(".")
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Category {
	Number_of_Divisions: u32,
	Division: Vec<String>,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Group {
	Name: String, // 13.K
    #[serde(default)]
	Number_of_Students: u32,
    #[serde(default)]
	Comments: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    Subgroup: Option<Vec<Subgroup>>,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Subgroup {
	Name: String, // 13.m.MaE
    #[serde(default)]
	Number_of_Students: u32,
    #[serde(default)]
	Comments: String
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Activities_List {
    #[serde(default)]
    Activity: Vec<Activity>,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Activity {
	Id: ActivityIndex,
    #[serde(skip_serializing_if = "Option::is_none")]
    Teacher: Option<Vec<TeacherRef>>,
    Subject: SubjectRef,
    #[serde(skip_serializing_if = "Option::is_none")]
	Activity_Tag: Option<Vec<ActivityTagRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    Students: Option<Vec<StudentSetRef>>,
    Active: bool,
	Total_Duration: u32,
	Duration: u32,
	Activity_Group_Id: ActivityIndex,
	#[serde(default)]
    Comments: String,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize, Default)]
struct Buildings_List {
    Building: Vec<Building>,
}
#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Building {
    Name: String,
    Long_Name: String,
    #[serde(default)]
    Code: String,
    #[serde(default)]
    Comments: String,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Rooms_List {
    #[serde(default)]
    Room: Vec<Room>,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Room {
    Name: String,
    Long_Name: String,
    #[serde(default)]
    Code: String,
    #[serde(default)]
    Comments: String,
	Capacity: u32,
    #[serde(rename = "Virtual")]
    Virtual_Room: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    Number_of_Sets_of_Real_Rooms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    Set_of_Real_Rooms: Option<Vec<Set_of_Real_Rooms>>, // omit if empty
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Set_of_Real_Rooms {
	Number_of_Real_Rooms: u32,
	Real_Room: Vec<RealRoomRef>,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Constraint {
    #[serde(default, rename = "$value")]
    attrs: Vec<ConstraintType>,
}

use std::collections::HashMap;

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct ConstraintType {
    Weight_Percentage: WeightPercentage,
    
    // These are custom fields ...
    //payload: ConstraintDetails,
    //id: u32,
    Active: bool,
    #[serde(default)]
    Comments: String,

    #[serde(flatten)]
    extra: HashMap<String, xValue>,
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
enum xValue {
    String(text),
    kvValue(kvValue),
}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct kvValue {
    #[serde(flatten)]
    extra: HashMap<String, xValue>,
}

//TODO: Where to put the constraint name?
// Should I gather the instances of each type together, e.g. mapping to list?
//#[allow(nonstandard_style)]
//#[derive(Debug, PartialEq, Serialize, Deserialize)]
//struct ConstraintType(u32);

//#[allow(nonstandard_style)]
//#[derive(Debug, PartialEq, Serialize, Deserialize)]
//struct ConstraintDetails {
//TODO
//}

#[allow(nonstandard_style)]
#[derive(Debug, PartialEq, Serialize, Deserialize, Default)]
struct Timetable_Generation_Options_List {
    Timetable_Generation_Option: Vec<String>, //???
}

type ActivityIndex = u32;
type ActivityTagRef = String;
type TeacherRef = String;
type SubjectRef = String;
type StudentSetRef = String;
type RealRoomRef = String;
type WeightPercentage = String;
