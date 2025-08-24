# Intercom

A simple demonstration of inter-thread communication in Go and Rust using channels.

## Overview

This project showcases how to use Go channels and Rust's `mpsc` (multiple producer, single consumer) channels for communication between threads. It demonstrates a common pattern in concurrent programming where one thread produces data and another thread consumes it.

## Features

- Uses Go channels and goroutines for thread communication
- Uses Rust's standard library `std::sync::mpsc` for thread communication
- Implements a buffered channel with a capacity of 10 items
- Demonstrates sending and receiving data between threads
- Shows proper channel closure and thread synchronization

## How It Works

1. The program creates a synchronized channel with a buffer size of 10
2. A separate thread is spawned to receive and print numbers from the channel
3. The main thread sends numbers 0-9 to the channel
4. After sending all numbers, the Go version closes the data channel, while the Rust version drops the transmitter to signal the end of communication.
5. The program waits for the receiver thread to finish processing all messages

## Running the Project

To run this project, you need Go installed on your system. Then execute:

```bash
go run main.go
```

To run the Rust version, you need Rust and Cargo installed (we recommend using Rustup), then execute:

```bash
cargo run
```

## Output

When you run the program, you should see output similar to:

```
finished sending numbers
0
1
2
3
4
5
6
7
8
9
```

## License

This project is available under the MIT License.

**Build using [TRAE](https://www.trae.ai/)**