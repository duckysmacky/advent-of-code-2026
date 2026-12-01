use std::{
    fs::File, 
    io::{self, BufRead, BufReader}, 
    path::PathBuf,
};

pub fn read_input(day: u8, part: u8, test: bool) -> Result<Vec<String>, String> {
    // build a path in form of "input/day_<{day}>/part_<{part}>.<test|data>"
    let mut path = PathBuf::from("input");
    path.push(format!("day_{}", day));
    path.push(format!("part_{}", part));
    path.set_extension(match test {
        true => "test",
        false => "data"
    });
    
    let file = File::open(&path).map_err(|err| {
        format!("Unable to open '{}': {}", path.display(), err)
    })?;

    let reader = BufReader::new(file);
    reader.lines()
        .collect::<io::Result<Vec<String>>>()
        .map_err(|err| {
            format!("Error reading '{}': {}", path.display(), err)
        })
}

