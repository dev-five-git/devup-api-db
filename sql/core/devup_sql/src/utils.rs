pub fn split_to_sort(sort: &str) -> (String, Option<String>) {
    let res = sort.split(":").collect::<Vec<&str>>();
    if res.len() == 1 {
        (res[0].to_string(), None)
    } else {
        (res[0].to_string(), Some(res[1].to_string()))
    }
}
