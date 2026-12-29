use bench::run_fixed_lobby;

const PLAYERS: [(&str, f64, u64); 16] = [
    ("Blodir", 68.40, 2),
    ("Dorsch123", 34.01, 2),
    ("Tim_Box", 30.13, 2),
    ("Classis_Victrix_EU", 29.83, 2),
    ("DARK_", 22.94, 2),
    ("AlohaDance", 14.00, 2),
    ("Opfrost", 13.02, 2),
    ("Miczi", 11.41, 2),
    ("purpleheart", 40.12, 2),
    ("[APM]OutOfMana", 36.55, 2),
    ("4theloveof4skin", 36.10, 2),
    ("[APM]Kiwi[Vdb]", 32.72, 2),
    ("[FUB]PrussianBaron", 19.67, 1),
    ("Trollslayer", 16.75, 2),
    ("tugyi", 13.61, 1),
    ("hihiii54_", 11.13, 1),
];

fn main() {
    run_fixed_lobby(&PLAYERS);
}
