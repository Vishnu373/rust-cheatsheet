// Example 1
fn simple_alias() {
    let v: Vec<i32> = vec![1, 2, 3];
    let num: &i32 = &v[2];

    println!("The value of num is {}", *num);
}

// Example 2
fn show_playlist(playlist: &Vec<String>) {
    for song in playlist {
        println!("- {}", song);
    }
}

fn playlist_fn() {
    let playlist = vec![
        String::from("Bohemian Rhapsody"),
        String::from("Hotel California"),
        String::from("Imagine"),
    ];

    // Alias 1: points at one song inside the playlist
    let now_playing = &playlist[1];

    // Alias 2: the function borrows the whole playlist
    show_playlist(&playlist);

    println!("Now playing: {}", now_playing);
}

// Example 3 - will throw an error
/*
fn not_allowed_alias() {
    let mut v: Vec<i32> = vec![1, 2, 3]; // created mutable vector
    let num: &i32 = &v[2]; // num is referencing index 2 (the third element)
    v.push(4); // added a new value to the vector; the vector is full, so push allocates a bigger space on the heap, copies the elements over and frees the old space
    println!("Third element is {}", *num); // the num variable is referencing the old space, which has been freed
}
*/

fn main() {
    simple_alias();
    playlist_fn();
}
