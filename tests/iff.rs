use terny::iff;

#[test]
fn readme_basic_usage() {
	let left = iff!("some text" == "some other text" ? "That's true!" : "Not quite :(");
	let right = if "some text" == "some other text" {
		"That's true!"
	} else {
		"Not quite :("
	};
	assert_eq!(left, right);
	assert_eq!(left, "Not quite :(");
}

#[test]
fn readme_assignment_usage() {
	let value = iff!(2 + 2 == 4
		? "math works"
		: "math is broken");
	assert_eq!(value, "math works");
}

#[test]
fn readme_inline_usage() {
	let value = iff!(1 < 2 ? "a" : "b");
	assert_eq!(value, "a");
}

#[test]
fn readme_nested_usage() {
	let expression_a = "nested true";
	let expression_b = "nested false";
	let expression_c = "outer false";

	let value = iff!(false
		? iff!(true ? expression_a : expression_b)
		: expression_c);
	assert_eq!(value, "outer false");

	let value = iff!(true
		? iff!(false ? expression_a : expression_b)
		: expression_c);
	assert_eq!(value, "nested false");

	let value = iff!(true
		? iff!(true ? expression_a : expression_b)
		: expression_c);
	assert_eq!(value, "nested true");
}

#[test]
fn nested_in_false_clause() {
	let value = iff!(false ? 1 : iff!(true ? 2 : 3));
	assert_eq!(value, 2);
}

#[test]
fn deeply_nested() {
	let value = iff!(1 == 1
		? iff!(2 == 3
			? iff!(4 == 4 ? 10 : 20)
			: iff!(5 == 5 ? 30 : 40))
		: 50);
	assert_eq!(value, 30);
}

#[test]
fn multiple_tokens_expression() {
	let value = iff!(true ? 1 + 2 + 3 : 4 * 5 * 6);
	assert_eq!(value, 6);
	assert_eq!(iff!(false ? 1 + 2 + 3 : 4 * 5 * 6), 120);
}

#[test]
fn conditions_with_various_operators() {
	const { assert!(iff!(true && !false ? true : false)) };
	const { assert!(!iff!(false || false ? true : false)) };
	assert_eq!(iff!((1 + 2) * 3 == 9 ? "yes" : "no"), "yes");
	assert_eq!(iff!(10 % 3 != 0 ? 1 : 0), 1);
	assert_eq!(iff!(2 > 1 && 3 <= 3 && 4 >= 4 && 5 < 6 ? 7 : 8), 7);
}

#[test]
fn condition_with_function_and_method_calls() {
	fn is_even(n: i32) -> bool {
		n % 2 == 0
	}

	let text = String::from("hello");
	assert_eq!(iff!(is_even(4) ? "even" : "odd"), "even");
	assert_eq!(iff!(text.len() == 5 ? "five" : "other"), "five");
}

#[test]
fn condition_with_path_containing_colons() {
	assert_eq!(iff!(std::cmp::max(3, 7) == 7 ? "max" : "other"), "max");
}

#[test]
fn branches_with_blocks_and_type_annotations() {
	let value = iff!(true
		? {
			let x: i32 = 10;
			x * 2
		}
		: {
			let x: i32 = 5;
			x * 2
		});
	assert_eq!(value, 20);
}

#[test]
fn branches_with_colons_inside_groups() {
	#[allow(clippy::redundant_closure_call)]
	let value = iff!(true ? (|x: i32| x + 1)(41) : (|x: i32| x)(0));
	assert_eq!(value, 42);

	let value = iff!(false
		? format!("{}:{}", "a", "b")
		: format!("{}:{}", "c", "d"));
	assert_eq!(value, "c:d");
}

#[test]
fn branches_with_struct_and_tuple_literals() {
	struct Point {
		x: i32,
		y: i32,
	}

	let point = iff!(true
		? Point { x: 1, y: 2 }
		: Point { x: 9, y: 9 });
	assert_eq!((point.x, point.y), (1, 2));

	let pair = iff!(false ? (1, 2) : (3, 4));
	assert_eq!(pair, (3, 4));
}

#[test]
fn branches_with_if_and_match_expressions() {
	let value = iff!(true
		? if false { 1 } else { 2 }
		: if true { 3 } else { 4 });
	assert_eq!(value, 2);

	let value = iff!(false
		? match 1 {
			1 => "one",
			_ => "other",
		}
		: match 2 {
			2 => "two",
			_ => "other",
		});
	assert_eq!(value, "two");
}

#[test]
fn branches_with_string_and_char_literals_containing_special_chars() {
	assert_eq!(iff!(true ? "a?b:c" : "x"), "a?b:c");
	assert_eq!(iff!(true ? '?' : ':'), '?');
	assert_eq!(iff!(true ? r#"raw ? : "quoted""# : "x"), r#"raw ? : "quoted""#);
}

#[test]
fn only_selected_branch_is_evaluated() {
	let value = iff!(true ? 10 : panic!("inactive branch must not be evaluated"));
	assert_eq!(value, 10);

	let value = iff!(false ? panic!("inactive branch must not be evaluated") : 20);
	assert_eq!(value, 20);
}

#[test]
fn works_in_const_context() {
	const VALUE: i32 = iff!(3 > 2 ? 100 : 200);
	const OTHER: i32 = iff!(3 < 2 ? 100 : 200);
	assert_eq!(VALUE, 100);
	assert_eq!(OTHER, 200);
}

#[test]
fn works_as_function_argument() {
	fn identity(value: i32) -> i32 {
		value
	}

	assert_eq!(identity(iff!(true ? 1 : 2)), 1);
	assert_eq!(identity(iff!(false ? 1 : 2)), 2);
}

#[test]
fn branch_expressions_with_arrays_and_indexing() {
	let values = iff!(true ? [1, 2, 3] : [4, 5, 6]);
	assert_eq!(values[1], 2);
	assert_eq!(iff!(true ? values[0] : values[2]), 1);
}

#[test]
fn paths_with_double_colon_in_branches() {
	assert_eq!(
		iff!(true ? std::cmp::Ordering::Equal : std::cmp::Ordering::Less),
		std::cmp::Ordering::Equal
	);
}
