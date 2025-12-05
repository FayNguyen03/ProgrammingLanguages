package main
import ("fmt"
"strconv"
"bufio"
"os"
"strings"
)

//task 1
//func prob_1(answer string) bool{
func prob_1() bool{
	fmt.Println("Question 1: What is the year of establishment of St. Olaf College?\nA.1862\nB.1877\nC.1866\nD.1874\nInput your answer:")
	var input string
	fmt.Scan(&input)
	if input == "D" || input == "d"{
		return true
	}
	return false
}

//task 3
func prob_2(input string) bool{
	//assume there is no punctuation in the string
	lengthInput := len(input)
	left := 0
	right:= lengthInput - 1
	input = strings.ToLower(input)  // Make all letters lowercase
	for left <= right{
		if input[left] != input[right]{
			return false
		}
		
		//handle whitespace
		left += 1
		for left < lengthInput && input[left] == ' '{
			left += 1
		} 
		right -= 1
		for right >= 0 && input[right] == ' '{
			right -= 1
		} 
	}
	return true
}

//task 4
func prob_3() float64{
	var total float64
	total = 0
	var input string
	for true{
		fmt.Println("Enter a number to continue:")
		fmt.Scan(&input)
		//return a string of the float and the error (in strconv package)
		value, err := strconv.ParseFloat(input, 64)
		
		//fmt.Println(err)
		//if the input string is a well-formed float, no error
		if err == nil{
			fmt.Println(value)
			total += float64(value)
		}else{
			break
		}
	}
	return total
}

//task 1
func main(){
	fmt.Println("Select a problem 1-3:(Invalid answer will end the program)")
	var input string
	fmt.Scan(&input)
	if input == "1"{
		isCorrect := prob_1()
		if isCorrect{
			fmt.Println("You have the correct answer!")
		}else{
			fmt.Println("Oops, your answer is incorrect!")
		}
	}else if input == "2"{
		fmt.Println("Input a string to check for palindrome:")
		var input_1 string
		//a bufio.Reader from the standard input 
		reader := bufio.NewReader(os.Stdin)
		// Read the line until \n appears
		line, _ := reader.ReadString('\n') 
		//Remove the \n character included in the line
    	input_1 = line[:len(line)-1]    
		//fmt.Println(input_1)
		//fmt.Scan(&input_1)
		isPalindrome := prob_2(input_1)
		if isPalindrome{
			fmt.Println("This is a palindrome")
		}else{
			fmt.Println("This is not a palindrome")
		}
	}else if input == "3"{
		totalValue := prob_3()
		fmt.Println("The running total was",totalValue)
	}else{
		fmt.Println("Your input is not valid. The program ends now!")
	}
}