trait CanWashDishes {}
trait CanWashCloth {}
trait CanSpeak {}

fn short_form<T: CanWashDishes>() {
    /* ... */
}

fn where_clause<T>()
where
    T: CanWashDishes,
{
    /* ... */
}

enum MyOption<T> {
    Some(T),
    None,
}

impl<T> MyOption<T> where T: CanWashDishes {}

impl<T: CanWashDishes> MyOption<T> {}

struct MyLongStuff<A, B, C> {
    a: A,
    b: B,
    c: C,
}

impl<A, B, C> MyLongStuff<A, B, C>
where
    A: CanWashDishes,
    B: CanWashCloth,
    C: CanSpeak,
{
}

impl<A: CanWashDishes, B: CanWashCloth, C: CanSpeak> MyLongStuff<A, B, C> {}

fn main() {}
