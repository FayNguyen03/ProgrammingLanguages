//[E0412]: 3
//[E0369]: 6
//[E0277]: 4
//[E0507]: 7
//[E0594]: 2
//[E0382]: 1
//[E0277]: 1
//Total: 24
use std::fmt;
use std::fmt::Display;


struct Rectangle<T> 
{
    base: T,
    height: T
}

impl<T: std::ops::Mul<Output = T>> Rectangle<T> 
{
    fn get_area(&self) -> T 
        where  T:Copy,
    {
        return self.base * self.height;
    }

    fn scale(&mut self, val:T)
        where  T:Copy,
    {
        
        self.base = self.base * val;
        self.height = self.height * val;
    }
}

impl<T: std::fmt::Display> Display for Rectangle<T> 
{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Rectangle with base:{} and height:{}", self.base, self.height)
    }
}

fn add_rectangle<T: std::ops::Add<Output = T>>(r_1:&Rectangle<T>, r_2:&Rectangle<T>) -> Result<Rectangle<T>, String>
where T: Copy + PartialEq
{
    if r_1.base == r_2.base{
        Ok(Rectangle{base:r_1.base, height:r_1.height+r_2.height})
    }
    else if r_1.height == r_2.height{
        Ok(Rectangle{base:r_1.base + r_2.base, height:r_1.height})
    }
    else{
        Err(String::from("the triangles are not compatible!"))
    }

}

fn print_rectangle_result<T: std::fmt::Display>(result: &Result<Rectangle<T>,String>){
    match result{
        Ok(n) => println!("Triangle result from the stack: {}", n),
        Err(e) => println!("Error is {}", e),
    }
}

fn main() {
    let mut r_1 = Rectangle{base:1, height:2};
    let r_2 = Rectangle{base:2, height:3};
    println!("{}", r_1.get_area());

    r_1.scale(2);
    println!("{}", r_1);

    let r_3 = add_rectangle(&r_1, &r_2);
    print_rectangle_result(&r_3);

    let r_4 = Rectangle{base:4, height:2};
    let r_5 = Rectangle{base:7, height:2};


    let r_6 = add_rectangle(&r_4, &r_5);
    print_rectangle_result(&r_6);


    let r_7 = Rectangle{base:2, height:2};
    let r_8 = Rectangle{base:7, height:3};


    let r_9 = add_rectangle(&r_7, &r_8);
    print_rectangle_result(&r_9);
}