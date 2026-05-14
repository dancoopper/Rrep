//TODO: fix the order of args so that it matches grep
// ./main text.txt "nobody"
use std::fs;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 && args.len() < 4 {
        //args[1] = filename
        //args[2-*] = text to look for
        let file_path = args[1].clone();
        let look_for_text = args[2].clone();

        let contents = fs::read_to_string(&file_path).expect("Should be able to read the file"); // add some error handalling

        if let Some(index) = contents.find(&look_for_text) {
            println!("found in file at index: {}", &index);
        } else {
            println!("text not found in file")
        }
        return;
        // println!("this is the file name: {}", &args[1]);
        // println!("this is the text: {}", &args[2]);
    } else {
        println!("that is not how you use this tool.");
        return;
    }
}
