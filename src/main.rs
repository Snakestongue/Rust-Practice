fn main() {
    //Variables
    //Signed: Pos/Neg (i)
    //Unsigned: zero or pos (s)
    //Floats: decimals (f) --> only 32/64
    let name = "Maeher"; //immutable
    //8-16-32-64 --> prob not need beyond 16 
    let age: u8 = 16;
    let grade: f32 = 3.991;
    
    //Conditionals
    // OR: \|\|, everything else is same as java
    if age > 18 {
        println!("You can vote!");
    } else {
        println!("You cannot vote!");
    }

    //Cool conditional
    let value = if age<5{
        "child"
    } else {
        "normal"
    };
    println!("{}",value);
    //printing
    println!("My name is {} and I am {}. I have a {} grade!", name, age, grade);
}