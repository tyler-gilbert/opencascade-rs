pub use inner::linked_kernel_version;

#[cxx::bridge]
mod inner {
    unsafe extern "C++" {
        include!("opencascade-sys/include/runtime_identity.hxx");

        pub fn linked_kernel_version() -> String;
    }
}
