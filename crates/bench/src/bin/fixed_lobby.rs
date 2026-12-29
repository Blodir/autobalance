use bench::run_fixed_lobby;

const PLAYERS: [(&str, f64, u64); 16] = [
    ("SK10", 43.55, 2),
    ("zaidka", 24.12, 2),
    ("bbaymgmt", 21.94, 0),
    ("aluminium_forger", 19.85, 2),
    ("Karlkuhl", 17.48, 2),
    ("[Normy]Sockstrangler", 13.33, 1),
    ("turtle420", 9.66, 1),
    ("Bill111111211", 9.65, 2),
    ("_Polygon", 32.73, 2),
    ("[APM]Glo", 24.57, 2),
    ("Drano24", 21.51, 2),
    ("Matta_tat_tat", 20.20, 2),
    ("Aruanthein", 19.46, 2),
    ("50__50Chance", 14.06, 2),
    ("Zorga", 5.09, 2),
    ("MadCatZA", 3.87, 2),
];

fn main() {
    run_fixed_lobby(&PLAYERS);
}
