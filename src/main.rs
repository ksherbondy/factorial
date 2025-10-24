fn main() {
	
	let mut factorial_values: Vec<u128> = Vec::new();
	let mut divided_values: Vec<u128> = Vec::new();

	//Even when using a large int value like u128 you have to make sure that the result size will not cause and overflow. Therefore set the input to 34 or less.
	factorial_iterator(&mut factorial_values);
	divide_factorials(&factorial_values, &mut divided_values);
	print_fac_vectors(&factorial_values, &divided_values);
	
	
}

fn factorial_iterator(vec1: &mut Vec<u128>) -> () {
	
	let mut accumulating_product: u128 = 720;
	
	for i in 7..=34 {
		accumulating_product *= i;
		vec1.push(accumulating_product);
	}

}

fn divide_factorials (vec1: &Vec<u128>, vec2: &mut Vec<u128>) -> () {
	for factorial_value in vec1 {
		let divided_value: u128 = factorial_value/720;
		vec2.push(divided_value);
	}
}

fn print_fac_vectors (vec1: &Vec<u128>, vec2: &Vec<u128>) -> () {
	for (factorial, ratio) in vec1.iter().zip(vec2.iter()) {
		println!("{} -> {}", *factorial, *ratio);
	}
}









