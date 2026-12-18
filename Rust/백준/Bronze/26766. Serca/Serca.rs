use std::io::{Read, stdin};

fn main() {
    let s = " @@@   @@@ 
@   @ @   @
@    @    @
@         @
 @       @ 
  @     @  
   @   @   
    @ @    
     @     
";

    let mut buf = String::new();
    stdin().read_to_string(&mut buf).unwrap();

    let n: usize = buf.trim().parse().unwrap();
    print!("{}", s.repeat(n))
}
