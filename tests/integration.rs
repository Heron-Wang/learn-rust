//! Integration tests for learn-rust service.
//!
//! These tests verify the HTML content integrity:
//! 1. All 18 chapters present
//! 2. CHAPTERS array properly closed
//! 3. Quiz elements exist (10 questions)
//! 4. Algorithm demos exist
//! 5. Nav matches sidebar categories
//! 6. No unclosed template literals
//! 7. render() function exists and is called

/// Test that the HTML file contains all expected chapter titles.
#[test]
fn test_html_contains_all_chapters() {
    let html = include_str!("../src/index.html");

    // Original 12 chapters
    for i in 1..=12 {
        let prefix = format!("{:02}.", i);
        assert!(
            html.contains(&format!("title:'{}", prefix)),
            "Missing chapter {}: {}",
            i,
            prefix
        );
    }

    // New chapters 13-18
    assert!(
        html.contains("title:'13. 宏"),
        "Missing chapter 13"
    );
    assert!(
        html.contains("title:'14. 编译与工具链"),
        "Missing chapter 14"
    );
    assert!(
        html.contains("title:'15. 工程化与 Cargo"),
        "Missing chapter 15"
    );
    assert!(
        html.contains("title:'16. 常用库介绍"),
        "Missing chapter 16"
    );
    assert!(
        html.contains("title:'17. 选择题练习"),
        "Missing chapter 17"
    );
    assert!(
        html.contains("title:'18. 算法编程实战"),
        "Missing chapter 18"
    );
}

/// Test that the CHAPTERS array is properly closed with ];.
#[test]
fn test_chapters_array_closed() {
    let html = include_str!("../src/index.html");

    let chapters_start = html
        .find("const CHAPTERS=[")
        .expect("CHAPTERS array not found");
    let render_start = html
        .find("function render()")
        .expect("render function not found");

    let chapters_section = &html[chapters_start..render_start];

    assert!(
        chapters_section.contains("];"),
        "CHAPTERS array is not closed with ]; — this causes a JS syntax error"
    );
}

/// Test that the quiz function and quiz elements exist.
#[test]
fn test_quiz_elements_exist() {
    let html = include_str!("../src/index.html");

    assert!(
        html.contains("function checkQuiz"),
        "checkQuiz function not found"
    );
    assert!(html.contains("quiz1"), "quiz container not found");

    let quiz_q_count = html.matches("quiz-q").count();
    assert!(
        quiz_q_count >= 10,
        "Expected at least 10 quiz questions, found {}",
        quiz_q_count
    );
}

/// Test that the algorithm demos exist.
#[test]
fn test_algorithm_demos_exist() {
    let html = include_str!("../src/index.html");

    assert!(html.contains("two_sum"), "two_sum algorithm not found");
    assert!(html.contains("fib_iterative"), "fib_iterative not found");
    assert!(html.contains("fib_recursive"), "fib_recursive not found");
    assert!(html.contains("fib_memo"), "fib_memo not found");
}

/// Test that nav has 4 categories matching sidebar.
#[test]
fn test_nav_matches_sidebar() {
    let html = include_str!("../src/index.html");

    assert!(html.contains("scrollToCh(0)"), "Nav: 入门 not found");
    assert!(html.contains("scrollToCh(4)"), "Nav: 核心 not found");
    assert!(html.contains("scrollToCh(8)"), "Nav: 进阶 not found");
    assert!(html.contains("scrollToCh(16)"), "Nav: 实战 not found");

    assert!(html.contains("<h3>入门</h3>"), "Sidebar: 入门 not found");
    assert!(html.contains("<h3>核心</h3>"), "Sidebar: 核心 not found");
    assert!(html.contains("<h3>进阶</h3>"), "Sidebar: 进阶 not found");
    assert!(html.contains("<h3>实战</h3>"), "Sidebar: 实战 not found");
}

/// Test that the HTML has no obvious template literal issues.
#[test]
fn test_html_has_even_backticks() {
    let html = include_str!("../src/index.html");

    let script_start = html.find("<script>").unwrap();
    let script_end = html.find("</script>").unwrap();
    let js = &html[script_start..script_end];

    let mut count = 0;
    let mut chars = js.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            chars.next(); // skip escaped char
        } else if c == '`' {
            count += 1;
        }
    }

    assert!(
        count % 2 == 0,
        "Unescaped backtick count is {} (odd) — likely an unclosed template literal",
        count
    );
}

/// Test that the render function exists and is called.
#[test]
fn test_render_function_exists() {
    let html = include_str!("../src/index.html");

    assert!(
        html.contains("function render()"),
        "render function not found"
    );
    assert!(html.contains("render();"), "render() not called");
    assert!(html.contains("go(0);"), "go(0) initial call not found");
}
