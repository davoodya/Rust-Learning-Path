fn main(){
    let mut x = 25;
    x = 27;
    println!("X is {x}");

    let mut person: (&str, i32, bool) = ("davood", 30, true);
    println!("Name: {}, Age: {}, is Active: {}", person.0, person.1, person.2);

    let (name, age, active) = person;
    println!("Name: {name}, Age: {age}, is Active: {active}");
    
    let emTuple: () = ();
    println!("{emTuple:?}");

    let elem = 5u8;
    println!("elem: {}", elem);

    let guess: u32 = "32".parse().expect("not number");
    println!("guess: {guess}");

    let num1 = 5;
    let num2 = 3.25;
    let scaled = num1 as f64 * num2;
    println!("Scaled: {scaled}");
}

fn repeatable(){
    let zeros = [0u8; 16];
    println!("{zeros:?}");
    

    let sevens = [7u8; 20];
    println!("{sevens:?}");
}