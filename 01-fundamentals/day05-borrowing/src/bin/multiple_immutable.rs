fn main()
{
    let name = String::from("Borshon");
    let ref1 = &name;
    let ref2 = &name;
    let ref3 = &name;

    println!("Ref 01 : {ref1}");
    println!("Ref 02 : {ref2}");
    println!("Ref 03 : {ref3}");
}