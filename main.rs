use std::fs::{File,self};
use xml::reader::{XmlEvent,EventReader};
use std::io;
use std::path::Path;

fn read_xml_characters<P: AsRef<Path>>(file_path: P)
-> Result<String, Box<dyn std::error::Error>>
{
    let file =  File::open(file_path)?;

    let event_reader = EventReader::new(file);

    let mut content = String::new();

    for event in event_reader.into_iter() 
    {
        let xml_event = event?;
        if let XmlEvent::Characters(text) = xml_event {
            content.push_str(&text);
        }
    }
    Ok(content)
}

fn main() -> Result<(), Box<dyn std::error::Error>>
{
    let dir_path = "docs.gl/gl4";
    let dir = fs::read_dir(dir_path)?;
    for file in dir 
    {
        let file_path  = file?.path();
        let content = read_xml_characters(&file_path)?;
        println!("{file_path:?} => {size}",size = content.len());
 
    }
  
    Ok(())
}