use std::sync::mpsc;
use std::thread;

fn main() {
    // Create a channel with a buffer size of 10
    let (tx, rx) = mpsc::sync_channel(10);
    
    // Spawn a thread to receive and print numbers
    let handle = thread::spawn(move || {
        // Iterate over received values
        for num in rx {
            println!("{}", num);
        }
    });
    
    // Send numbers 0-9 to the channel
    for i in 0..10 {
        tx.send(i).unwrap();
    }
    println!("finished sending numbers");
    
    // Drop the transmitter to close the channel
    drop(tx);
    
    // Wait for the receiver thread to finish
    handle.join().unwrap();
}