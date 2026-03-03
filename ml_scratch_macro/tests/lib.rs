use ml_scratch_macro::mat;

#[test]
fn test_mat_macro() {
    #[derive(Debug, PartialEq)]
    struct Mat {
        data: Vec<f64>,
        rows: usize,
        cols: usize,
    }

    impl Mat {
        fn from_vec(data: Vec<f64>, rows: usize, cols: usize) -> Self {
            assert_eq!(data.len(), rows * cols);
            Mat { data, rows, cols }
        }
    }

    let res = mat![
        1, 2, 3;
        4, 5, 6;
    ];

    assert_eq!(
        res,
        Mat {
            data: vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            rows: 2,
            cols: 3
        }
    );

    let res = mat![
        1, 2;
        4, 5;
        7, 8;
    ];

    assert_eq!(
        res,
        Mat {
            data: vec![1.0, 2.0, 4.0, 5.0, 7.0, 8.0],
            rows: 3,
            cols: 2
        }
    );

    let res = mat![
        f64::NAN, 2;
        4, 5;
    ];

    assert_ne!(
        res,
        Mat {
            data: vec![f64::NAN, 2.0, 4.0, 5.0],
            rows: 2,
            cols: 2
        }
    );
}
