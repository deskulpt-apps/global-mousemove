// cargo run --example listen

fn main() {
    global_mousemove::listen(|event| {
        println!("Mouse: ({}, {})", event.x, event.y,);
    })
    .unwrap_or_else(|e| {
        panic!("Failed to listen to mousemove events: {e:?}");
    });
}
