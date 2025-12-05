//Task 1
fn is_same_parity(vector_int: &Vec<i32>) -> bool{
    let mut even: bool = true;
    let mut odd: bool = true;
    for &val in vector_int{
        even = even && (val % 2 == 0);
        odd = odd && (val % 2 == 1);
    }
    return even || odd;

}

//Task 2

fn match_game(val: &(bool, i32)) -> (bool, i32){
    match val {
        (true, num @ 0..=100) =>{
            return (true, num * 2);
        }

        (true, num @ -100..=-1) =>{
            return (true, num * 10);
        }

        _ =>{
            return (false, -1);
        }
    }
}

// Task 3
struct Person{
    name: String,
    age: i32,
    hobby: String
}

impl Person{
    fn display(&self) -> (){
        println!("{} is {} years old and likes {}.", self.name, self.age, self.hobby);
    }
    fn have_birthday(&mut self) -> (){
        self.age += 1;
    }
}

fn main(){
    //Task 1
    println!("Task 1:");
    let vectors_int: Vec<Vec<i32>> = vec![vec![2, 2, 6, 10], vec![1, 7, 9, 101], vec![234, 22, 66, 18], vec![1, 7, 8, 12, 101], vec![1, 111, 1099, 44, 17]];
    //in Rust do not need to declare type of the loop var through an array
    for array in &vectors_int{
        if is_same_parity(array){
            println!("The array {:?} is same parity", array);
        }
        else{
            println!("The array {:?} is not same parity", array);
        }
    }
    //Task 2
    println!("Task 2:");
    let match_tuples: Vec<(bool, i32)> = vec![(true, 96), (true, -18), (true, 195), (false,5)];
    //in Rust do not need to declare type of the loop var through an array
    for tuple in &match_tuples{
            println!("Input: {:?} Output: {:?}", tuple, match_game(tuple));
    }

    //Test 3
    println!("Task 3:");
    let mut fay: Person = Person{
        name: String::from("Fay"),
        age: 20,
        hobby: String::from("reading detective novels")
    };

    fay.display();
    fay.have_birthday();
    fay.display();

    let mut danny: Person = Person{
        name: String::from("Daniel"),
        age: 18,
        hobby: String::from("reading manga")
    };
    danny.display();
    danny.have_birthday();
    danny.display();
}