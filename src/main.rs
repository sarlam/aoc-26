use std::path::Path;

mod input;
mod ids;

fn main() {
    println!("Hello, world!");

    let d11_file: &Path = Path::new("input/d1-1");
    println!("d1-1: {:?}", ids::multiply_n_frequent_ids(3, input::read_ids(d11_file)));
}

#[cfg(test)]
mod test {

}
