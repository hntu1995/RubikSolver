use rubik_solver::cube::{
    format_moves, parse_moves, random_scramble_seeded, simplify_moves, validate_cube, Color, Cube,
    CubieCube, Face, Move, ValidationError,
};
use rubik_solver::i18n::{self, Language};
use rubik_solver::scanner::{classify_all_faces_calibrated, rgb_to_lab, sample_grid_rgb, RectNorm};
use rubik_solver::solver::{solve, SolverMethod};

#[test]
fn facelet_and_cubie_moves_match_for_all_18_moves() {
    let base_cube = Cube::solved();
    let centers = base_cube.centers();

    for &mv in &Move::ALL {
        let mut fc = base_cube;
        fc.apply_move(mv);

        let mut cc = CubieCube::from_cube(&base_cube).unwrap();
        cc.apply_move(mv);
        let roundtrip = cc.to_cube_with_centers(centers);

        assert_eq!(
            fc, roundtrip,
            "Cube and CubieCube disagree on move {}",
            mv
        );
    }

    // Also verify after a multi-move scramble so non-trivial permutations & orientations interact
    let scramble = parse_moves("R U2 F' D L2 B R' F U D' B2 L").unwrap();
    let mut fc = base_cube;
    let mut cc = CubieCube::solved();
    for mv in scramble {
        fc.apply_move(mv);
        cc.apply_move(mv);
        assert_eq!(
            fc,
            cc.to_cube_with_centers(centers),
            "Diverged after move {mv}"
        );
    }
}

#[test]
fn move_identities_hold() {
    for &mv in &Move::ALL {
        let mut c = Cube::solved();
        for _ in 0..4 {
            c.apply_move(mv);
        }
        assert!(c.is_solved(), "{mv}^4 did not return to solved");

        let mut c2 = Cube::solved();
        c2.apply_move(mv);
        c2.apply_move(mv.inverse());
        assert!(c2.is_solved(), "{mv} * {mv}^-1 did not return to solved");
    }

    // Sexy move (R U R' U') * 6 == identity
    let sexy = parse_moves("R U R' U'").unwrap();
    let mut c = Cube::solved();
    for _ in 0..6 {
        c.apply_moves(&sexy);
    }
    assert!(c.is_solved(), "Sexy move * 6 should be identity");

    // T-perm * 2 == identity
    let tperm = parse_moves("R U R' U' R' F R2 U' R' U' R U R' F'").unwrap();
    let mut c = Cube::solved();
    for _ in 0..2 {
        c.apply_moves(&tperm);
    }
    assert!(c.is_solved(), "T-perm * 2 should be identity");
}

#[test]
fn parser_formatter_and_simplifier() {
    let input = "R U’ R' F2, D L2 B'";
    let parsed = parse_moves(input).unwrap();
    assert_eq!(format_moves(&parsed), "R U' R' F2 D L2 B'");

    assert!(parse_moves("R X U").is_err());
    assert!(parse_moves("R4").is_err());

    let redundant = parse_moves("R R R U U' F2 F2 D U D'").unwrap();
    let simplified = simplify_moves(&redundant);
    assert_eq!(format_moves(&simplified), "R' U");
}

#[test]
fn validator_catches_invalid_cubes() {
    // Valid solved cube
    assert!(validate_cube(&Cube::solved()).is_ok());

    // Duplicate center
    let mut dup_center = Cube::solved();
    dup_center.stickers[Face::R.index() * 9 + 4] = Color::White;
    assert_eq!(
        validate_cube(&dup_center),
        Err(ValidationError::DuplicateCenters(Color::White))
    );

    // Wrong color count
    let mut bad_count = Cube::solved();
    bad_count.stickers[0] = Color::Red;
    assert!(matches!(
        validate_cube(&bad_count),
        Err(ValidationError::InvalidColorCount { .. })
    ));

    // Single corner twist parity error
    let mut twisted = CubieCube::solved();
    twisted.co[0] = 1;
    let twisted_cube = twisted.to_cube_with_centers(Cube::solved().centers());
    assert_eq!(
        validate_cube(&twisted_cube),
        Err(ValidationError::CornerTwistParity)
    );

    // Single edge flip parity error
    let mut flipped = CubieCube::solved();
    flipped.eo[0] = 1;
    let flipped_cube = flipped.to_cube_with_centers(Cube::solved().centers());
    assert_eq!(
        validate_cube(&flipped_cube),
        Err(ValidationError::EdgeFlipParity)
    );

    // 2-edge swap parity error
    let mut swapped = CubieCube::solved();
    swapped.ep.swap(0, 1);
    let swapped_cube = swapped.to_cube_with_centers(Cube::solved().centers());
    assert_eq!(
        validate_cube(&swapped_cube),
        Err(ValidationError::PermutationParity)
    );

    // Impossible corner (duplicate piece with valid counts)
    let mut dup_corner = CubieCube::solved();
    dup_corner.cp[1] = dup_corner.cp[0];
    let _ = dup_corner;
    let mut swapped_stickers = Cube::solved();
    // Swap two corner stickers directly without changing counts -> impossible corner
    let a = 8; // U8 (White)
    let b = 9; // R0 (Red)
    swapped_stickers.stickers.swap(a, b);
    // Actually swapping two stickers of the same corner twists it; test swap across different pieces:
    let mut impossible = Cube::solved();
    impossible.stickers[0] = Color::Red; // ULB U-facelet
    impossible.stickers[10] = Color::White; // UR R-facelet (corner<->edge swap preserves counts!)
    assert!(matches!(
        validate_cube(&impossible),
        Err(ValidationError::InvalidCornerPiece(_)) | Err(ValidationError::InvalidEdgePiece(_))
    ));
}

#[test]
fn beginner_solver_fuzz_200_scrambles() {
    for seed in 0..200u64 {
        let scramble = random_scramble_seeded(25, seed);
        let mut cube = Cube::solved();
        cube.apply_moves(&scramble);

        let sol = solve(&cube, SolverMethod::Beginner)
            .unwrap_or_else(|e| panic!("Beginner failed on seed {seed}: {e}"));

        // Verify step-by-step state consistency
        let mut replay = cube;
        let flat = sol.flat_steps();
        assert_eq!(flat.len(), sol.total_moves);
        for (idx, (_, _, step)) in flat.iter().enumerate() {
            replay.apply_move(step.mv);
            assert_eq!(
                replay, step.state_after,
                "State mismatch at step {} on seed {seed}",
                idx + 1
            );
        }
        assert!(
            replay.is_solved(),
            "Beginner did not solve cube on seed {seed}"
        );
    }
}

#[test]
fn beginner_solver_handles_rotated_centers() {
    // White on D, F, R, B, L (not just default U)
    let rotations: Vec<&str> = vec!["", "x", "x'", "z", "z'", "x2"];
    for (i, rot) in rotations.into_iter().enumerate() {
        let mut cube = Cube::solved();
        if !rot.is_empty() {
            // Manually rotate centers by applying matching sticker permutation via cube rotation
            let mut centers = cube.centers();
            match i {
                1 => centers = [Color::Green, Color::Red, Color::Yellow, Color::Blue, Color::Orange, Color::White], // White on B
                2 => centers = [Color::Blue, Color::Red, Color::White, Color::Green, Color::Orange, Color::Yellow], // White on F
                3 => centers = [Color::Orange, Color::White, Color::Green, Color::Red, Color::Yellow, Color::Blue], // White on R
                4 => centers = [Color::Red, Color::Yellow, Color::Green, Color::Orange, Color::White, Color::Blue], // White on L
                5 => centers = [Color::Yellow, Color::Red, Color::Blue, Color::White, Color::Orange, Color::Green], // White on D
                _ => {}
            }
            cube = Cube::solved_with_centers(centers);
        }

        let scramble = random_scramble_seeded(20, 1000 + i as u64);
        cube.apply_moves(&scramble);

        let sol = solve(&cube, SolverMethod::Beginner)
            .unwrap_or_else(|e| panic!("Beginner failed for center rotation #{i}: {e}"));
        let mut replay = cube;
        for (_, _, step) in sol.flat_steps() {
            replay.apply_move(step.mv);
        }
        assert!(
            replay.is_solved(),
            "Beginner failed to solve rotated center #{i}"
        );
    }
}

#[test]
fn kociemba_solver_fuzz_50_scrambles() {
    for seed in 0..50u64 {
        let scramble = random_scramble_seeded(25, 500 + seed);
        let mut cube = Cube::solved();
        cube.apply_moves(&scramble);

        let sol = solve(&cube, SolverMethod::Kociemba)
            .unwrap_or_else(|e| panic!("Kociemba failed on seed {seed}: {e}"));

        assert!(
            sol.total_moves <= 22,
            "Kociemba returned {} moves (>22) on seed {seed}",
            sol.total_moves
        );

        let mut replay = cube;
        for (_, _, step) in sol.flat_steps() {
            replay.apply_move(step.mv);
            assert_eq!(replay, step.state_after);
        }
        assert!(
            replay.is_solved(),
            "Kociemba did not solve cube on seed {seed}"
        );
    }
}

#[test]
fn scanner_color_calibration_handles_lighting_shifts() {
    // Sanity check Lab conversion (white has high L, black has low L)
    let w_lab = rgb_to_lab([255, 255, 255]);
    let k_lab = rgb_to_lab([0, 0, 0]);
    assert!(w_lab.l > 99.0);
    assert!(k_lab.l < 1.0);

    // Build a scrambled cube and simulate warm (+25R, -20B) and cool (-15R, +20B) lighting
    let scramble = random_scramble_seeded(15, 42);
    let mut cube = Cube::solved();
    cube.apply_moves(&scramble);

    for (label, dr, dg, db) in [("warm", 25i16, 4i16, -20i16), ("cool", -15i16, 0i16, 20i16)] {
        let mut samples = [[[0u8; 3]; 9]; 6];
        for f in 0..6 {
            for s in 0..9 {
                let base = cube.stickers[f * 9 + s].rgb();
                samples[f][s] = [
                    (base[0] as i16 + dr).clamp(0, 255) as u8,
                    (base[1] as i16 + dg).clamp(0, 255) as u8,
                    (base[2] as i16 + db).clamp(0, 255) as u8,
                ];
            }
        }
        let classified = classify_all_faces_calibrated(&samples);
        assert_eq!(
            classified, cube.stickers,
            "Calibrated classification failed under {label} lighting"
        );
    }

    // Verify grid sampler averages a uniform synthetic 90×90 RGB image correctly
    let mut img = vec![0u8; 90 * 90 * 3];
    for y in 0..90 {
        for x in 0..90 {
            let cell_idx = (y / 30) * 3 + (x / 30);
            let rgb = Color::ALL[cell_idx % 6].rgb();
            let i = (y * 90 + x) * 3;
            img[i] = rgb[0];
            img[i + 1] = rgb[1];
            img[i + 2] = rgb[2];
        }
    }
    let sampled = sample_grid_rgb(&img, 90, 90, RectNorm::new(0.0, 0.0, 1.0, 1.0));
    for i in 0..9 {
        assert_eq!(sampled[i], Color::ALL[i % 6].rgb());
    }
}

#[test]
fn i18n_en_and_vi_explanations_are_complete_and_distinct() {
    // All 18 moves have non-empty, distinct EN and VI action & hand-guide text
    for &mv in &Move::ALL {
        let act_en = i18n::move_action(mv, Language::En);
        let act_vi = i18n::move_action(mv, Language::Vi);
        assert!(!act_en.is_empty() && !act_vi.is_empty());
        assert_ne!(act_en, act_vi, "move_action should differ for {mv}");

        let guide_en = i18n::move_hand_guide(mv, Language::En);
        let guide_vi = i18n::move_hand_guide(mv, Language::Vi);
        assert!(!guide_en.is_empty() && !guide_vi.is_empty());
        assert_ne!(guide_en, guide_vi, "move_hand_guide should differ for {mv}");
    }

    // All ValidationError variants localize cleanly into both EN and VI
    let errors = [
        ValidationError::DuplicateCenters(Color::White),
        ValidationError::InvalidColorCount {
            color: Color::Red,
            found: 10,
        },
        ValidationError::InvalidCornerPiece(0),
        ValidationError::DuplicateCornerPiece,
        ValidationError::InvalidEdgePiece(1),
        ValidationError::DuplicateEdgePiece,
        ValidationError::CornerTwistParity,
        ValidationError::EdgeFlipParity,
        ValidationError::PermutationParity,
    ];
    for err in &errors {
        let en = i18n::validation_error_text(err, Language::En);
        let vi = i18n::validation_error_text(err, Language::Vi);
        assert!(!en.is_empty() && !vi.is_empty());
        assert_ne!(en, vi, "validation error should differ for {err:?}");
    }

    // Both Beginner and Kociemba solutions carry non-empty localized stages & step explanations
    let scramble = random_scramble_seeded(20, 777);
    let mut cube = Cube::solved();
    cube.apply_moves(&scramble);

    for method in [SolverMethod::Beginner, SolverMethod::Kociemba] {
        let sol = solve(&cube, method).unwrap();
        assert!(!sol.stages.is_empty());
        for stage in &sol.stages {
            for lang in [Language::En, Language::Vi] {
                assert!(!stage.localized_name(lang).is_empty());
                assert!(!stage.localized_goal(lang).is_empty());
                assert!(!stage.localized_tip(lang).is_empty());
            }
            assert_ne!(
                stage.localized_name(Language::En),
                stage.localized_name(Language::Vi)
            );
            for step in &stage.steps {
                assert_ne!(
                    step.localized_action(Language::En),
                    step.localized_action(Language::Vi)
                );
                assert_ne!(
                    step.localized_hand_guide(Language::En),
                    step.localized_hand_guide(Language::Vi)
                );
                assert_ne!(
                    step.localized_reason(Language::En),
                    step.localized_reason(Language::Vi)
                );
            }
        }
    }
}

#[test]
fn formula_catalog_and_solver_formula_tags_are_valid() {
    assert_eq!(i18n::FORMULAS.len(), 8);

    for f in i18n::FORMULAS {
        let parsed = parse_moves(f.notation)
            .unwrap_or_else(|e| panic!("Formula '{}' failed to parse: {e}", f.id));
        assert_eq!(
            parsed.len(),
            f.tokens.len(),
            "Token count mismatch for formula '{}'",
            f.id
        );
        for (i, mv) in parsed.iter().enumerate() {
            assert_eq!(
                mv.to_string(),
                f.tokens[i],
                "Token {i} mismatch for formula '{}'",
                f.id
            );
        }
        assert!(!f.name(Language::En).is_empty() && !f.name(Language::Vi).is_empty());
        assert_ne!(f.name(Language::En), f.name(Language::Vi));
        assert!(!f.when(Language::En).is_empty() && !f.when(Language::Vi).is_empty());
        assert_ne!(f.when(Language::En), f.when(Language::Vi));
        assert!(!f.effect(Language::En).is_empty() && !f.effect(Language::Vi).is_empty());
        assert_ne!(f.effect(Language::En), f.effect(Language::Vi));
        assert!(!f.memory(Language::En).is_empty() && !f.memory(Language::Vi).is_empty());
        assert_ne!(f.memory(Language::En), f.memory(Language::Vi));
    }

    // Verify formula_for_reason resolves for every algorithm StepReason
    let alg_reasons = [
        i18n::StepReason::InsertCrossFlipped,
        i18n::StepReason::PopCornerToTop,
        i18n::StepReason::RightTrigger,
        i18n::StepReason::EjectMiddleEdge,
        i18n::StepReason::InsertMiddleRight,
        i18n::StepReason::InsertMiddleLeft,
        i18n::StepReason::TopCrossAlg,
        i18n::StepReason::SuneAlg,
        i18n::StepReason::NiklasAlg,
        i18n::StepReason::TwistCornerCycle,
    ];
    for reason in alg_reasons {
        assert!(
            i18n::formula_for_reason(reason).is_some(),
            "Expected formula for {reason:?}"
        );
    }

    // Verify Beginner solutions attach valid formula_step indices
    let mut saw_formula_step = false;
    for seed in 0..20u64 {
        let scramble = random_scramble_seeded(25, 2000 + seed);
        let mut cube = Cube::solved();
        cube.apply_moves(&scramble);
        let sol = solve(&cube, SolverMethod::Beginner).unwrap();
        for (_, _, step) in sol.flat_steps() {
            if let Some((k, n)) = step.formula_step {
                let f = step
                    .formula()
                    .expect("formula_step must only appear on formula-tagged steps");
                assert!(k >= 1 && k <= n, "Invalid formula_step ({k}/{n})");
                assert_eq!(n as usize, f.tokens.len(), "Formula token len mismatch");
                saw_formula_step = true;
            }
        }
    }
    assert!(saw_formula_step, "Expected at least one formula-tagged step");
}
