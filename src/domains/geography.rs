//! Geography, a stub: the particular terrain of this town, as the LiveTown game has it.
//!
//! Expected to cover: topography (height, slope, low ground), the water that is there
//! (its rivers, lakes, coast, wells), its vegetation and soil, latitude and altitude,
//! where places are and the distances between them, and neighbouring communities.
//!
//! It differs from `weather`, which is what the sky does from day to day: geography is
//! the fixed (or slowly changing) ground that weather, disasters and ecology act on.
//! Today those features sit in each city's `climate` entry and in the `ecology` settings;
//! this module should become their one source. `movement` would read its distances.
//!
//! Nothing here is run or registered yet.
