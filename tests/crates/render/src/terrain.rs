use super::*;

#[test]
fn chunk_has_four_vertices_per_tile_and_a_real_bounding_box() {
    let map = TileMap::generate(64, 64, 1);
    let m = build_chunk(&map, 1, 1);
    assert_eq!(m.vertices.len(), (CHUNK * CHUNK * 4) as usize);
    assert!(m.min.cmplt(m.max).all());
}

#[test]
fn edge_chunks_are_clipped_to_the_map() {
    let map = TileMap::generate(40, 40, 1);
    assert_eq!(build_chunk(&map, 1, 1).vertices.len(), 8 * 8 * 4);
}

#[test]
fn quad_indices_split_along_the_a_c_diagonal() {
    assert_eq!(quad_indices(2), vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
}

#[test]
fn slopes_facing_the_light_are_brighter() {
    let flat = tile_color(Terrain::Grass, [1.0; 4], 0, 0);
    let lit = tile_color(Terrain::Grass, [0.0, 1.0, 1.0, 0.0], 0, 0);
    assert!(lit[1] > flat[1]);
}
