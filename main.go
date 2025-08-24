package main

import "fmt"

func main() {
	intChan := make(chan int, 10)
	syncChan := make(chan struct{})

	go func() {
		for num := range intChan {
			fmt.Println(num)
		}
		close(syncChan)
	}()

	for i := range 10 {
		intChan <- i
	}
	fmt.Println("finished sending numbers")
	close(intChan)

	<-syncChan
}