fn main() {
    println!(
        "entry_future_bytes={}",
        std::mem::size_of_val(&shuriken::run())
    );
    println!(
        "wrapped_entry_future_bytes={}",
        std::mem::size_of_val(&async { shuriken::run().await })
    );
    println!(
        "bus_event_bytes={}",
        std::mem::size_of::<shuriken::bus::BusEvent>()
    );
}
