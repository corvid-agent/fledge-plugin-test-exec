#[link(wasm_import_module = "fledge")]
extern "C" {
    fn recv(ptr: *mut u8, max_len: i32) -> i32;
    fn send(ptr: *const u8, len: i32);
    fn exit(code: i32);
    fn exec(ptr: *const u8, len: i32) -> i32;
}

static mut PASS: u32 = 0;
static mut FAIL: u32 = 0;

fn fledge_recv() -> Vec<u8> {
    let mut buf = vec![0u8; 65536];
    let len = unsafe { recv(buf.as_mut_ptr(), buf.len() as i32) };
    buf.truncate(len.max(0) as usize);
    buf
}

fn fledge_send(msg: &str) {
    unsafe { send(msg.as_ptr(), msg.len() as i32) };
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            _ => out.push(ch),
        }
    }
    out
}

fn output(text: &str) {
    fledge_send(&format!(r#"{{"type":"output","text":"{}"}}"#, json_escape(text)));
}

fn pass(msg: &str) {
    unsafe { PASS += 1 };
    output(&format!("  \u{2713} PASS: {msg}\n"));
}

fn fail(msg: &str) {
    unsafe { FAIL += 1 };
    output(&format!("  \u{2717} FAIL: {msg}\n"));
}

fn header(title: &str) {
    output(&format!("\n=== {title} ===\n"));
}

fn fledge_exec(command: &str) -> String {
    let req = format!(r#"{{"command":"{}"}}"#, json_escape(command));
    let _resp_len = unsafe { exec(req.as_ptr() as *const u8, req.len() as i32) };
    let resp = fledge_recv();
    String::from_utf8_lossy(&resp).to_string()
}

fn fledge_exec_with_cwd(command: &str, cwd: &str) -> String {
    let req = format!(r#"{{"command":"{}","cwd":"{}"}}"#, json_escape(command), json_escape(cwd));
    let _resp_len = unsafe { exec(req.as_ptr() as *const u8, req.len() as i32) };
    let resp = fledge_recv();
    String::from_utf8_lossy(&resp).to_string()
}

fn test_basic_echo() {
    header("BASIC EXEC");
    let resp = fledge_exec("echo hello world");
    if resp.contains("hello world") {
        pass("echo returns correct stdout");
    } else {
        fail(&format!("echo stdout missing 'hello world': {resp}"));
    }
}

fn test_exit_code_success() {
    header("EXIT CODES");
    let resp = fledge_exec("true");
    if resp.contains(r#""code":0"#) || resp.contains(r#""code": 0"#) {
        pass("'true' returns code 0");
    } else {
        fail(&format!("expected code 0: {resp}"));
    }
}

fn test_exit_code_failure() {
    let resp = fledge_exec("false");
    if resp.contains(r#""code":1"#) || resp.contains(r#""code": 1"#) {
        pass("'false' returns code 1");
    } else {
        // Some shells may use different codes
        if !resp.contains(r#""code":0"#) && !resp.contains(r#""code": 0"#) {
            pass("'false' returns non-zero code");
        } else {
            fail(&format!("expected non-zero code: {resp}"));
        }
    }
}

fn test_stderr_capture() {
    header("STDERR");
    let resp = fledge_exec("echo error-output >&2");
    if resp.contains("error-output") {
        pass("stderr captured in response");
    } else {
        fail(&format!("stderr not captured: {resp}"));
    }
}

fn test_multiline_output() {
    header("MULTILINE");
    let resp = fledge_exec("printf 'line1\\nline2\\nline3'");
    if resp.contains("line1") && resp.contains("line2") && resp.contains("line3") {
        pass("multiline output captured");
    } else {
        fail(&format!("multiline output incomplete: {resp}"));
    }
}

fn test_pipe() {
    header("PIPES & SHELL FEATURES");
    let resp = fledge_exec("echo 'abc def ghi' | tr ' ' '\\n' | wc -l");
    let resp_trimmed = resp.trim();
    if resp_trimmed.contains("3") {
        pass("pipe chain works");
    } else {
        fail(&format!("pipe chain failed: {resp}"));
    }
}

fn test_env_in_command() {
    let resp = fledge_exec("echo $((2 + 3))");
    if resp.contains("5") {
        pass("shell arithmetic works");
    } else {
        fail(&format!("shell arithmetic failed: {resp}"));
    }
}

fn test_negative_no_filesystem() {
    header("NEGATIVE — OTHER CAPABILITIES BLOCKED");
    match std::fs::read_to_string("/project/Cargo.toml") {
        Ok(_) => fail("filesystem accessible without capability"),
        Err(_) => pass("filesystem blocked (no capability granted)"),
    }
}

fn test_negative_no_network() {
    match std::net::TcpStream::connect("8.8.8.8:53") {
        Ok(_) => fail("network accessible without capability"),
        Err(_) => pass("network blocked (no capability granted)"),
    }
}

fn test_negative_no_process_spawn() {
    match std::process::Command::new("echo").arg("pwned").output() {
        Ok(_) => fail("direct process spawn succeeded (should only work via fledge::exec)"),
        Err(_) => pass("direct process spawn blocked (WASI p1 has no spawn)"),
    }
}

fn main() {
    let _init = fledge_recv();

    output("fledge-plugin-test-exec v0.1.0\n");
    output("Capability: exec=true (all others denied)\n");
    output("Tests that WASM plugins can execute host commands via fledge::exec\n");

    test_basic_echo();
    test_exit_code_success();
    test_exit_code_failure();
    test_stderr_capture();
    test_multiline_output();
    test_pipe();
    test_env_in_command();
    test_negative_no_filesystem();
    test_negative_no_network();
    test_negative_no_process_spawn();

    let (p, f) = unsafe { (PASS, FAIL) };
    let total = p + f;
    header("SUMMARY");
    output(&format!("  {total} tests: {p} passed, {f} failed\n\n"));

    if f == 0 {
        output("  RESULT: exec capability works correctly.\n\n");
    } else {
        output(&format!("  WARNING: {f} test(s) failed!\n\n"));
    }

    unsafe { exit(if f == 0 { 0 } else { 1 }) };
    unreachable!();
}
