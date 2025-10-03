// rcli csv -i input.csv -o output.json --header -d ','

use clap::Parser;
use csv::Reader;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
struct Player {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Position")]
    position: String,
    #[serde(rename = "DOB")]
    dob: String,
    #[serde(rename = "Nationality")]
    nationality: String,
    #[serde(rename = "Kit Number")]
    kit: u8,
}

#[derive(Debug, Parser)]
#[command(name = "rcli", version, author, about, long_about = None)]
struct Opts {
    #[command(subcommand)]
    cmd: SubCommand,
}

#[derive(Debug, Parser)]
enum SubCommand {
    #[command(name = "csv", about = "Show CSV, or convert CSV to other formats")]
    Csv(CsvOpts),
}

#[derive(Debug, Parser)]
struct CsvOpts {
    #[arg(short, long, value_parser = verify_input_file)]
    input: String,

    #[arg(short, long, default_value = "output.json")] // "output.json".into()
    output: String,

    #[arg(short, long, default_value_t = ',')]
    delimiter: char,

    #[arg(long, default_value_t = true)]
    header: bool,
}

fn main() {
    let opts = Opts::parse();
    match opts.cmd {
        // SubCommand::Csv(ref opts) => {
        //     let mut reader = Reader::from_path(opts.input.clone()).unwrap();
        //     let records = reader
        //         .deserialize()
        //         .map(|record| record.unwrap())
        //         .collect::<Vec<Player>>();
        //     println!("{:?}", records);
        // }
        SubCommand::Csv(ref opts) => {
            let mut reader = Reader::from_path(opts.input.clone()).unwrap();
            for result in reader.deserialize() {
                let record: Player = result.unwrap();
                println!("{:?}", record);
            }
        }
    }
    println!("{:?}", opts);
}

// fn verify_input_file(filename: &str) -> Result<String, String> {
fn verify_input_file(filename: &str) -> Result<String, &'static str> {
    if Path::new(filename).exists() {
        Ok(filename.into())
    } else {
        // Err("File does not exist".into())
        Err("File does not exist")
    }
}
