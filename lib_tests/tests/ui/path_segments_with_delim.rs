use struct_path::path_segments;

struct TestStruct {
    value_str: String,
}

fn main() {
    let _ = path_segments!(TestStruct::value_str; delim = "/");
}
