# Finnish Train Statistics

A project on these topics for the HDD5020 Foundations of Information Processing course at LUT University:
- Data Acquisition (Collection)
- Data Cleaning & Preprocessing
- Exploratory Data Analysis (EDA)
- Data Visualization & Reporting

## Setup

If the Rust build fails because of an incompatible macOS SDK, set `SDKROOT` in your user-level Cargo configuration to an installed SDK compatible with your linker.
For example on macOS this should be placed in `~/.cargo/config.toml`.
```toml 
[env] 
SDKROOT = "/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"
```