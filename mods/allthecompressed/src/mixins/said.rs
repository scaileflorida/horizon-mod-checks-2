fn said() {
    for trouble in ::mod_allthecompressed::stacking::unsaid() {
        match trouble {
            ::mod_allthecompressed::stacking::Trouble::Warning(text) => ::log::warn!("AllTheCompressed: {text}"),
            ::mod_allthecompressed::stacking::Trouble::Error(text) => ::log::error!("AllTheCompressed: {text}"),
        }
    }
}
