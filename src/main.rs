fn main() {
    // if condition getting assigned to a variable
    let condition = true;
    let new_a = if condition {5} else {6};

    println!("The number is {new_a}");

    // check loop
    let mut counter = 0;

    let result = loop{
        counter += 1;

        if counter == 10{
            break counter * 2;
        }
    };
    println!("The result of the output is {result}");

    let mut count = 0;
    'counting_up: loop{
        println!("count: {count}");
        let mut remaining = 10;

        loop{
            println!("remaining: {remaining}");
            if remaining == 9{
                break;
            }
            if count == 2{
                break 'counting_up;
            }
            remaining -= 1;
        }
        count += 1;
    }
    println!("End Count = {count}");

    //conditional loops
    let mut _number = 3;
    while _number != 0{
        println!("{_number}!");

        _number -= 1;

    };
    println!("LIFT_OFF!!!");

    //for loop
    let fruits = ["Orange", "Banana", "Mango", "Grapes", "Pomegrante"];
    for index in fruits{
        println!("I like {} fruit",index);
    }

    for i in (1..4).rev(){
        println!("{i}!");
    }
    println!("Dhamaka!!!");
}
