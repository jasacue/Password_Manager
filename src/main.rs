use clap::{builder::PossibleValue,Parser,ValueEnum};
use passwords::PasswordGenerator;   
use std::fmt::Display;
use std::collections::HashMap;
use std::fs;
use std::io;

//Using parser wasn't working here. After a ton of debugging, getting rid of Parser here makes it so the project would actually build
//using cargo. It now runs becuase length is a custom value, and that needs all these from derive, rather than just Parser.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Length{
    Eight,
    Sixteen,
    ThirtyTwo,
}

impl Display for Length{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self{
            Self::Eight => write!(f, "8"),
            Self::Sixteen => write!(f, "16"),
            Self::ThirtyTwo => write!(f, "32"),
        }
    }
}

impl ValueEnum for Length {
    fn value_variants<'a>() -> &'a [Self] {
        &[Self::Eight, Self::Sixteen, Self::ThirtyTwo]
    }

    fn to_possible_value(&self) -> Option<PossibleValue> {
        match self {
            Self::Eight => Some(PossibleValue::new("8")),
            Self::Sixteen => Some(PossibleValue::new("16")),
            Self::ThirtyTwo => Some(PossibleValue::new("32")),
        }
    }
}

// Function to save the HashMap to a JSON file
fn save_passwords(passes: &HashMap<&String, &String>, filename: &str) -> io::Result<()> {
    // Convert the HashMap into a pretty-printed JSON string
    let json_data = serde_json::to_string_pretty(passes)?;
    
    // Write the JSON string to the specified file
    fs::write(filename, json_data)?;
    
    Ok(())
}


#[derive(Parser)]
enum Command{
    Add{
        #[clap(short, long)]
        service: String,
        #[clap(short, long)]
        username: Option<String>,
        #[clap(short, long)]
        password: String,
    },
    Generate{
        #[clap(short, long, default_value_t = Length::Sixteen)]
        length: Length, //Need to make a length Enum
        #[clap(short, long, default_value_t = false)]
        symbols: bool,
        #[clap(short('U'), long, default_value_t = true)]
        uppercase: bool,
        #[clap(short('u'), long, default_value_t = true)]
        lowercase: bool,
        #[clap(short, long, default_value_t = true)]
        numbers: bool,
        #[clap(short, long, default_value_t = 1)]
        count: usize,
    },
    List{},
    Save{},

}

#[derive(Parser)]
#[clap(name = "Password Manager", about = "This is my first rust project, it is a simple password manager")]
struct Args{
    #[clap(subcommand)]
    command: Command,
}

fn main(){
    let args: Args = Args::parse();
    //hashmap that will store all of the passwords
    let mut passes = HashMap::new();

    //match is basically a switch statment in rust.
    match args.command{
        Command::Add{
        service,
        username, 
        password, 
        } => {
            //add command logic here.
            let combined = format!("Username: {}, Password: {}", username.unwrap_or("No username provided".to_string()), password);
            passes.insert(&service, &combined);

            match save_passwords(&passes, "passwords.json") {
                Ok(_) => println!("Password successfully saved to passwords.json!"),
                Err(e) => eprintln!("Failed to save passwords: {}", e),
            }
        }
        Command::Generate{ 
        
        length,     //if an argument isn't passed in the command line for any of these, the value will be the pre-determined defualt 
        symbols,   //value that I made in the enum.
        uppercase, 
        lowercase,
        numbers,
        count,
        } => {
            let pg: PasswordGenerator = PasswordGenerator::new()
            .length(length.to_string().parse::<usize>().unwrap()) //parse the length enum into a usize, if I dont put this here it dies.
            .lowercase_letters(lowercase)
            .uppercase_letters(uppercase)
            .numbers(numbers)
            .symbols(symbols)
            .strict(true);
        //This makes it so it doesn't crash, and if it does it will print the error for me.
            match pg.generate(count){
                Ok(passwords) => {
                    for password in passwords{
                        println!("{}", password);
                    }
                }
                Err(e) => {
                    eprintln!("Error generating password: {}", e);
                }
            }

        }
        Command::List{

        }=>{
            
        }
        Command::Save{

        }=>{}

    } 
}




/* Originally i was going to use this and try and use command line arguments and manually code it all.
    Instead im using clap (a crate for rust for command line handling)

    let args: Vec<String> = env::args().collect(); //Collets command line arguments
    println!("arguments: {?}" args); //prints out the collected arguments
*/