
// pub enum List {
//     Empty,
//     Elem(i32, Box<List>),
// } // layout 1. Bad 

// pub enum List {
//     Empty,
//     ElemThenEmpty(i32),
//     ElemThenNotEmpty(i32, Box<List>),
// } // layout 2. Contradictory due to ElemThenNotEmpty. Also doesn't save any space as null ptr optimization cannot happen

struct Node {
    elem: i32,
    next: List,
}
pub struct List {
    head: Link,
}

enum Link {
    Empty,
    More(Box<Node>),
}

fn main() {
    // let list: List<i32> = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
    // recursive structures must be boxed
    // println!("{:?}", list);
}