use std::borrow::{Borrow, ToOwned};
use std::ops::Deref;

/// A Copy-on-Write smart pointer.
pub enum Cow<'a, B: ?Sized + 'a>
where
    B: ToOwned,
{
    // Holds a reference to the borrowed data.
    Borrowed(&'a B),
    // Holds the owned version of the data.
    Owned(<B as ToOwned>::Owned),
}

impl<'a, B: ?Sized> Deref for Cow<'a, B>
where
    B: ToOwned,
{
    type Target = B;

    fn deref(&self) -> &B {
        match self {
            // If it's borrowed, just return the reference.
            Cow::Borrowed(borrowed) => borrowed,
            // If it's owned, borrow the underlying data using the `Borrow` trait.
            Cow::Owned(owned) => owned.borrow(),
        }
    }
}

impl<'a, B: ?Sized> Cow<'a, B>
where
    B: ToOwned,
{
    /// Acquires a mutable reference to the owned form of the data.
    /// Clones the data if it is not already owned.
    pub fn to_mut(&mut self) -> &mut <B as ToOwned>::Owned {
        match self {
            Cow::Borrowed(borrowed) => {
                // Here is the "Copy on Write". We clone the data
                let owned = borrowed.to_owned();

                // Replace our current state with the Owned variant
                *self = Cow::Owned(owned);

                // And return a mutable reference to the new owned data.
                if let Cow::Owned(new_owned) = self {
                    new_owned
                } else {
                    unreachable!() // We just set it to Owned, so this is safe.
                }
            }

            // If we already own the data, just give back a mutable reference.
            Cow::Owned(owned) => owned,
        }
    }

    /// Extracts the owned data. Clones it if it is currently borrowed.
    pub fn into_owned(self) -> <B as ToOwned>::Owned {
        match self {
            Cow::Borrowed(borrowed) => borrowed.to_owned(),
            Cow::Owned(owned) => owned,
        }
    }
}

fn remove_spaces<'a>(input: &'a str) -> Cow<'a, str> {
    if input.contains(' ') {
        // Spaces found: We need to modify.
        // We start with a borrowed Cow, call `to_mut()` to clone it into
        // a String, and then filter out the spaces.
        let mut cow = Cow::Borrowed(input);
        let owned_string = cow.to_mut(); // Clones here!
        owned_string.retain(|c| c != ' ');
        cow
    } else {
        // No spaces found: We return the borrowed reference. No allocation happens!
        Cow::Borrowed(input)
    }
}

fn main() {
    let text_with_spaces = "hello world";
    let text_without_spaces = "helloworld";

    let cow1 = remove_spaces(text_with_spaces);
    let cow2 = remove_spaces(text_without_spaces);

    // Using `matches!` macro to prove what state the CoW pointer is in
    assert!(matches!(cow1, Cow::Owned(_)));
    assert!(matches!(cow2, Cow::Borrowed(_)));

    println!("Result 1: {}", &*cow1); // Prints "helloworld"
    println!("Result 2: {}", &*cow2); // Prints "helloworld"
}
