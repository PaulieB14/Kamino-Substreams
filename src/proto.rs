pub mod kamino {
    pub mod v1 {
        include!(concat!(env!("OUT_DIR"), "/kamino.v1.rs"));
    }
}
