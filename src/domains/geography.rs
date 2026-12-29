//! Geography, a stub: the land itself, as the LiveTown game has it.
//!
//! Expected to cover: topography (height, slope, low ground), water (rivers, lakes, coast,
//! wells), vegetation and soil, the climate that follows from these and the latitude,
//! places and the distances between them, and neighbouring communities.
//!
//! Today this is scattered: each city's `climate` (latitude, altitude, vegetation, water,
//! seismicity, low ground, coast) is read by `weather` and `disasters`, and the lake or
//! river and its size are set in `ecology`. This module should become their one source.
//! `movement` would read its distances.
//!
//! Nothing here is run or registered yet.
