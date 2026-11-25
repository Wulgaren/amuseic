use serde::{Deserialize, Serialize};

use super::constants::{
    MESH_BLUR_DOWNSAMPLE, MESH_BLUR_RADIUS_POINTS_PER_SECOND, MESH_DEFAULT_BLACK_SCRIM,
    MESH_DEFAULT_BRIGHTNESS, MESH_DEFAULT_CONTRAST, MESH_DEFAULT_SATURATE,
    MESH_DEFAULT_WHITE_SCRIM, MESH_INSTANCE_SCRIM_STEP, MESH_MAX_BLUR_RADIUS, MESH_RENDER_SCALE,
    MESH_RENDER_SCALE_LIGHTWEIGHT, MESH_TRANSITION_DURATION, MESH_WARP_PERIOD_DIVISOR,
};

const TWO_PI: f64 = std::f64::consts::TAU;
const DEG_TO_RAD: f64 = std::f64::consts::PI / 180.0;


#[rustfmt::skip]
pub const MESH_LANDSCAPE_BASE_FROM: [f32; 162] = [
    0.0, 0.0,  0.13, 0.0,  0.25, 0.0,  0.38, 0.0,  0.5, 0.0,  0.63, 0.0,  0.75, 0.0,  0.88, 0.0,  1.0, 0.0,
    0.0, 0.13,  0.13, 0.13,  0.25, 0.13,  0.38, 0.13,  0.5, 0.13,  0.63, 0.13,  0.75, 0.13,  0.88, 0.13,  1.0, 0.13,
    0.0, 0.25,  0.13, 0.25,  0.25, 0.25,  0.38, 0.25,  0.5, 0.25,  0.63, 0.25,  0.75, 0.25,  0.88, 0.25,  1.0, 0.25,
    0.0, 0.38,  0.13, 0.38,  0.25, 0.38,  0.38, 0.38,  0.5, 0.38,  0.63, 0.38,  0.75, 0.38,  0.88, 0.38,  1.0, 0.38,
    0.0, 0.5,  0.13, 0.5,  0.25, 0.5,  0.38, 0.5,  0.5, 0.5,  0.63, 0.5,  0.75, 0.5,  0.88, 0.5,  1.0, 0.5,
    0.0, 0.63,  0.13, 0.63,  0.25, 0.63,  0.38, 0.63,  0.5, 0.63,  0.63, 0.63,  0.75, 0.63,  0.88, 0.63,  1.0, 0.63,
    0.0, 0.75,  0.13, 0.75,  0.25, 0.75,  0.38, 0.75,  0.5, 0.75,  0.63, 0.75,  0.75, 0.75,  0.88, 0.75,  1.0, 0.75,
    0.0, 0.88,  0.13, 0.88,  0.25, 0.88,  0.38, 0.88,  0.5, 0.88,  0.63, 0.88,  0.75, 0.88,  0.88, 0.88,  1.0, 0.88,
    0.0, 1.0,  0.13, 1.0,  0.25, 1.0,  0.38, 1.0,  0.5, 1.0,  0.63, 1.0,  0.75, 1.0,  0.88, 1.0,  1.0, 1.0,
];

#[rustfmt::skip]
pub const MESH_LANDSCAPE_PRESETS_TO: [[f32; 162]; 5] = [
    [
        -0.2292, -0.0529,  -0.0402, -0.127,  0.1116, -0.3122,  0.0923, -0.336,  1.1205, -0.164,  1.0089, -0.0635,  1.1205, -0.0529,  1.1116, -0.0899,  1.1979, -0.0741,
        -0.2202, 0.2685,  0.0238, 0.1435,  0.0997, 0.0933,  0.0774, 0.1091,  0.75, 0.0933,  0.7738, 0.1091,  0.7991, 0.1435,  1.2798, 0.088,  1.1801, 0.1435,
        -0.1667, 0.3611,  0.0432, 0.25,  0.1116, 0.25,  0.0923, 0.2791,  0.5387, 0.2791,  0.5908, 0.3161,  0.625, 0.3161,  0.9896, 0.2791,  1.0893, 0.2341,
        -0.1176, 0.4544,  0.0625, 0.3909,  0.1503, 0.4418,  0.1637, 0.4306,  0.4836, 0.3909,  0.6161, 0.4544,  0.6458, 0.4544,  0.7411, 0.3909,  1.064, 0.338,
        -0.0625, 0.5344,  0.0997, 0.5159,  0.2664, 0.5721,  0.2589, 0.5721,  0.4836, 0.5344,  0.7113, 0.5344,  0.7411, 0.5344,  0.7991, 0.5159,  1.0461, 0.5,
        -0.0402, 0.6574,  0.375, 0.713,  0.3929, 0.6574,  0.375, 0.625,  0.5, 0.6038,  0.7991, 0.5721,  0.808, 0.625,  0.875, 0.625,  1.0461, 0.6435,
        -0.0298, 0.7685,  0.3586, 0.9041,  0.4063, 0.8003,  0.4568, 0.75,  0.625, 0.6574,  0.8616, 0.67,  0.8408, 0.713,  0.8943, 0.7288,  1.1265, 0.8214,
        -0.0402, 0.9041,  0.2589, 1.0152,  0.4747, 0.9676,  0.4568, 0.8882,  0.7411, 0.8538,  0.8616, 0.8538,  0.8408, 0.875,  0.9211, 0.9438,  1.1116, 0.9676,
        -0.0625, 1.0979,  0.0238, 1.2196,  0.3304, 1.0688,  0.375, 1.0,  0.7887, 1.0556,  0.8408, 1.0556,  0.875, 1.0688,  0.9435, 1.0688,  1.0893, 1.2196,
    ],
    [
        -0.1726, -0.1984,  0.0551, -0.2593,  0.2158, -0.2593,  0.3839, -0.1984,  0.5119, -0.1984,  0.6473, -0.1243,  0.744, -0.2698,  1.0179, -0.4259,  1.2515, -0.2698,
        0.0, 0.0562,  0.125, 0.1971,  0.2381, 0.2679,  0.375, 0.2917,  0.5, 0.2202,  0.625, 0.125,  0.8467, -0.1111,  1.0, -0.1528,  1.1042, 0.0146,
        -0.0193, 0.0357,  0.125, 0.1766,  0.25, 0.25,  0.375, 0.3082,  0.5, 0.25,  0.625, 0.1766,  0.7887, 0.0146,  0.9598, -0.0648,  1.0551, -0.0172,
        0.0, 0.3353,  0.125, 0.3896,  0.2167, 0.3444,  0.375, 0.3231,  0.5119, 0.3772,  0.625, 0.3353,  0.7768, 0.1025,  0.9464, 0.0562,  1.0685, 0.1647,
        -0.0521, 0.5192,  0.125, 0.4471,  0.2229, 0.3824,  0.375, 0.3444,  0.5119, 0.3933,  0.6577, 0.4353,  0.75, 0.4677,  0.8601, 0.4353,  1.1473, 0.2345,
        -0.0402, 0.6442,  0.125, 0.5192,  0.2277, 0.4,  0.375, 0.3664,  0.5119, 0.4074,  0.6577, 0.4677,  0.75, 0.5,  0.8527, 0.4471,  1.128, 0.2345,
        -0.0253, 0.7718,  0.1116, 0.5675,  0.2339, 0.4353,  0.3708, 0.4219,  0.5148, 0.4353,  0.6726, 0.5,  0.7649, 0.578,  0.8601, 0.5357,  1.1622, 0.3082,
        -0.0253, 0.9041,  0.0982, 0.7718,  0.2381, 0.6872,  0.375, 0.6442,  0.5119, 0.6442,  0.6577, 0.6872,  0.8229, 0.7348,  0.875, 0.875,  1.2411, 1.1343,
        -0.0521, 1.1005,  0.0982, 1.0556,  0.2277, 1.0556,  0.3557, 1.0556,  0.5, 1.1587,  0.625, 1.1799,  0.7649, 1.3677,  0.8958, 1.4841,  1.0685, 1.3519,
    ],
    [
        -0.064, -0.1323,  0.0893, -0.1614,  0.25, -0.0608,  0.5729, -0.1614,  0.6771, -0.1614,  0.7292, -0.1614,  0.7634, -0.1217,  0.875, -0.0608,  1.0164, -0.0423,
        -0.0714, 0.1091,  0.2054, 0.0985,  0.2292, 0.1091,  0.375, 0.125,  0.5357, 0.2077,  0.6131, 0.25,  0.6458, 0.125,  0.75, -0.0284,  1.0164, 0.1091,
        -0.0565, 0.25,  0.1696, 0.2077,  0.1771, 0.2262,  0.2143, 0.2262,  0.375, 0.1759,  0.625, 0.2937,  0.6369, 0.3161,  0.6652, 0.2262,  1.0104, 0.2262,
        -0.0565, 0.375,  0.0997, 0.375,  0.125, 0.375,  0.1771, 0.3882,  0.3616, 0.2077,  0.6131, 0.3406,  0.6548, 0.3406,  0.7068, 0.375,  1.0313, 0.3538,
        -0.1429, 0.6058,  0.1414, 0.5,  0.1563, 0.5,  0.1949, 0.5,  0.5193, 0.2937,  0.6964, 0.4517,  0.7158, 0.4517,  0.7902, 0.4841,  1.0461, 0.4841,
        -0.0714, 0.6753,  0.2054, 0.625,  0.2054, 0.625,  0.2292, 0.625,  0.6131, 0.375,  0.7158, 0.5298,  0.7634, 0.5456,  0.8557, 0.625,  1.0789, 0.625,
        -0.0565, 0.8108,  0.2143, 0.75,  0.2292, 0.75,  0.25, 0.7315,  0.6652, 0.6865,  0.7634, 0.6462,  0.8095, 0.7077,  0.8914, 0.75,  1.0923, 0.75,
        -0.0565, 0.9306,  0.2054, 0.9067,  0.2054, 0.9306,  0.2292, 0.9411,  0.625, 0.875,  0.7634, 0.7718,  0.8557, 0.8108,  0.939, 0.8538,  1.0789, 0.9306,
        0.0, 1.0,  -0.0714, 1.2169,  0.125, 1.4021,  0.25, 1.0794,  0.625, 1.0794,  0.7902, 1.0794,  0.875, 1.0794,  0.9509, 1.0582,  1.0104, 1.0794,
    ],
    [
        -0.2292, -0.3968,  0.0699, -0.3439,  0.2217, -0.1799,  0.3512, -0.1376,  0.6533, -0.2407,  0.6845, -0.164,  0.7753, -0.3148,  0.9494, -0.3677,  1.381, -0.5476,
        -0.1711, 0.0827,  -0.0387, -0.1263,  0.25, 0.125,  0.2887, 0.125,  0.5, 0.125,  0.5565, 0.125,  0.7827, -0.0787,  0.9182, -0.1799,  1.2039, -0.0628,
        -0.1057, 0.2209,  0.0268, 0.1918,  0.25, 0.25,  0.2679, 0.2844,  0.2887, 0.2685,  0.3958, 0.2844,  0.6771, 0.125,  0.9702, 0.0542,  1.2113, 0.1091,
        -0.1176, 0.2983,  0.1101, 0.33,  0.25, 0.42,  0.317, 0.42,  0.3571, 0.42,  0.3958, 0.42,  0.6369, 0.2983,  0.9107, 0.2844,  1.2113, 0.33,
        -0.1533, 0.375,  0.1533, 0.375,  0.2292, 0.42,  0.375, 0.5,  0.4301, 0.5377,  0.4583, 0.5377,  0.6845, 0.4735,  0.811, 0.4735,  1.1369, 0.463,
        -0.0938, 0.5728,  0.1533, 0.4054,  0.3363, 0.5,  0.4167, 0.5377,  0.5, 0.625,  0.5476, 0.6991,  0.7887, 0.6118,  0.8378, 0.588,  1.1563, 0.5608,
        -0.0789, 0.75,  0.25, 0.5608,  0.3958, 0.5608,  0.4732, 0.625,  0.5402, 0.75,  0.5967, 0.7976,  0.8839, 0.7361,  0.8839, 0.7811,  1.1563, 0.6389,
        -0.1057, 0.9226,  0.125, 0.875,  0.2976, 0.875,  0.4464, 0.8882,  0.5908, 0.9041,  0.625, 0.875,  0.9702, 0.9041,  1.0268, 1.0,  1.1726, 1.0443,
        -0.0387, 1.1138,  0.0878, 1.1349,  0.2292, 1.1138,  0.4301, 1.1852,  0.625, 1.2804,  0.625, 1.3254,  1.0372, 1.2328,  0.9568, 1.2328,  1.0938, 1.2328,
    ],
    [
        -0.0952, -0.1561,  0.0997, -0.1561,  0.2396, -0.0847,  0.3586, -0.0608,  0.4926, -0.0608,  0.6086, -0.1561,  0.7426, -0.1772,  0.8616, -0.1561,  1.064, -0.2275,
        -0.0521, 0.0933,  -0.0521, 0.3062,  0.2708, 0.375,  0.375, 0.3485,  0.4926, 0.3062,  0.625, 0.2335,  0.75, 0.125,  0.875, -0.0337,  1.064, -0.1772,
        -0.125, 0.3611,  0.0789, 0.5,  0.2827, 0.4147,  0.3824, 0.375,  0.4926, 0.33,  0.625, 0.25,  0.75, 0.1812,  0.8988, 0.0146,  1.0804, -0.123,
        -0.0952, 0.5119,  0.1518, 0.5344,  0.2827, 0.4683,  0.3824, 0.4147,  0.4926, 0.375,  0.625, 0.2851,  0.7589, 0.2163,  0.8988, 0.2335,  1.119, 0.4147,
        -0.0521, 0.625,  0.2827, 0.5344,  0.2961, 0.5985,  0.3646, 0.5119,  0.4926, 0.3995,  0.6324, 0.3062,  0.7589, 0.2619,  0.9286, 0.3062,  1.1071, 0.4683,
        -0.1399, 0.6938,  0.2902, 0.5721,  0.2604, 0.6759,  0.3586, 0.5344,  0.5, 0.4286,  0.6414, 0.33,  0.8006, 0.3062,  0.9673, 0.375,  1.119, 0.5985,
        -0.0521, 0.7897,  0.192, 0.8294,  0.25, 0.75,  0.2708, 0.6759,  0.5, 0.5119,  0.7738, 0.5589,  0.8988, 0.7315,  0.9286, 0.713,  1.119, 0.75,
        -0.0685, 0.9438,  0.1518, 0.9438,  0.1979, 0.875,  0.25, 0.957,  0.5, 0.7718,  0.7738, 0.7315,  0.936, 0.9755,  1.0, 1.0205,  1.1726, 0.957,
        -0.0283, 1.0873,  0.0997, 1.1561,  0.125, 1.1799,  0.2604, 1.1243,  0.4926, 1.0688,  0.8006, 1.0873,  0.9167, 1.1376,  1.0313, 1.2698,  1.1548, 1.3228,
    ],
];

#[rustfmt::skip]
pub const MESH_PORTRAIT_PRESETS: [([f32; 72], [f32; 72]); 5] = [
    (
        [
            0.0, 0.0,  0.2, 0.0,  0.4, 0.0,  0.6, 0.0,  0.8, 0.0,  1.0, 0.0,
            0.0, 0.2,  -0.0933, 0.4,  0.4, 0.2,  0.6, 0.2,  0.3653, 0.1335,  1.0, 0.2,
            0.0, 0.4,  0.4232, 0.359,  0.3429, 0.5349,  0.6, 0.4,  0.832, 0.4148,  1.0, 0.4,
            0.0, 0.6,  0.2, 0.6,  0.2293, 0.7775,  0.7829, 0.5595,  0.6514, 0.7302,  1.0, 0.6,
            0.0, 0.8,  0.2, 0.8,  0.28, 0.9195,  0.4773, 0.8,  0.8, 0.8,  1.0, 0.8,
            0.0, 1.0,  0.6514, 1.1073,  0.4, 1.0,  1.0, 1.0317,  1.0, 1.1302,  1.0, 1.0,
        ],
        [
            0.0, 0.0,  0.2, 0.0,  0.4, 0.0,  0.6, 0.0,  0.8, 0.0,  1.0, 0.0,
            0.0, 0.2,  -0.0933, 0.4,  0.4, 0.2,  0.6, 0.2,  0.8587, 0.2234,  1.0, 0.2,
            0.0, 0.4,  0.4526, 0.6053,  0.3429, 0.5349,  0.6, 0.4,  0.832, 0.4148,  1.0, 0.4,
            0.0, 0.6,  0.2, 0.6,  0.2293, 0.7775,  0.7829, 0.5595,  0.6514, 0.7302,  1.0, 0.6,
            0.0, 0.8,  0.2, 0.8,  0.28, 0.9195,  0.4773, 0.8,  0.8, 0.8,  1.0, 0.8,
            0.0, 1.0,  0.6514, 1.1073,  0.4, 1.0,  1.0, 1.0317,  1.0, 1.1302,  1.0, 1.0,
        ],
    ),
    (
        [
            0.0, 0.0,  0.2, 0.0,  0.4, 0.0,  0.6, 0.0,  0.8, 0.0,  1.0, 0.0,
            0.0, 0.2,  0.3265, 0.3839,  0.4, 0.2,  0.462, 0.3424,  0.683, 0.2797,  1.0, 0.2,
            0.0, 0.4,  0.2, 0.4,  0.4, 0.4,  0.6, 0.4903,  0.6574, 0.4903,  1.1357, 0.4,
            -0.1173, 0.4597,  0.3771, 0.4384,  0.6415, 0.5947,  0.8254, 0.6935,  0.9334, 0.5862,  1.0, 0.6,
            -0.0437, 0.6533,  0.2, 0.6618,  0.683, 0.7362,  0.8139, 0.833,  0.9104, 0.8085,  1.0, 0.8,
            0.0, 1.0,  0.2, 1.0,  0.4, 1.0,  0.6, 1.0,  0.8, 1.0,  1.0, 1.0,
        ],
        [
            0.0, 0.0,  0.2, 0.0,  0.4, 0.0,  0.6, 0.0,  0.8, 0.0,  1.0, 0.0,
            0.0, 0.2,  0.2437, 0.4392,  0.4, 0.2,  0.462, 0.3424,  0.683, 0.2797,  1.0, 0.2,
            0.0, 0.4,  0.1494, 0.4787,  0.4, 0.5063,  0.6966, 0.516,  0.8139, 0.4478,  1.1357, 0.4,
            -0.1173, 0.4597,  0.2437, 0.6085,  0.6414, 0.5756,  0.8254, 0.6935,  0.9334, 0.5862,  1.0, 0.6,
            -0.0437, 0.6533,  0.2, 0.6618,  0.683, 0.7362,  0.8139, 0.833,  0.9104, 0.8085,  1.0, 0.8,
            0.0, 1.0,  0.2, 1.0,  0.4, 1.0,  0.6, 1.0,  0.8, 1.0,  1.0, 1.0,
        ],
    ),
    (
        [
            0.0, 0.0,  0.2, 0.0,  0.4, 0.0,  0.7465, -0.0935,  0.9702, -0.0872,  1.5935, -0.0308,
            -0.1675, 0.2878,  0.7185, 0.3087,  0.5952, 0.0728,  0.7823, 0.0815,  0.9318, 0.301,  1.1369, 0.3756,
            0.0, 0.4,  0.3295, 0.4607,  0.7823, 0.3087,  0.7465, 0.365,  0.9514, 0.4305,  1.1514, 0.4424,
            0.0, 0.6,  0.2, 0.6,  0.3295, 0.4424,  0.5703, 0.5,  0.7887, 0.4847,  1.0, 0.6,
            0.0, 0.8,  0.2414, 0.7926,  0.0418, 0.7303,  0.5952, 0.4688,  0.9433, 0.6929,  1.0, 0.8,
            0.0, 1.0,  0.2, 1.0,  0.4, 1.0,  0.6, 1.0,  0.8, 1.0,  1.0, 1.0,
        ],
        [
            0.0, 0.0,  0.2, 0.0,  0.4, 0.0,  0.7465, -0.0935,  0.9702, -0.0872,  1.5935, -0.0308,
            -0.1675, 0.2878,  0.5414, 0.2825,  0.5952, 0.0728,  0.7823, 0.0815,  0.9318, 0.301,  1.1369, 0.3756,
            0.0, 0.4,  0.2881, 0.4479,  0.7823, 0.3087,  0.8363, 0.3661,  0.9514, 0.4305,  1.1514, 0.4424,
            0.0, 0.6,  0.177, 0.6,  0.4, 0.4775,  0.5703, 0.5,  0.7887, 0.4847,  1.0, 0.6,
            0.0, 0.8,  0.2414, 0.7926,  0.1499, 0.7324,  0.5952, 0.5623,  0.9433, 0.6929,  1.0, 0.8,
            0.0, 1.0,  0.2, 1.0,  0.4, 1.0,  0.6, 1.0,  0.8, 1.0,  1.0, 1.0,
        ],
    ),
    (
        [
            0.0, 0.0,  0.2, 0.0,  0.4, 0.0,  0.7465, -0.0935,  0.9702, -0.0872,  1.5935, -0.0308,
            -0.1675, 0.2878,  0.7185, 0.3087,  0.5952, 0.0728,  0.7823, 0.0815,  0.9318, 0.301,  1.1369, 0.3756,
            0.0, 0.4,  0.3295, 0.4607,  0.7823, 0.3087,  0.7465, 0.365,  0.9514, 0.4305,  1.1514, 0.4424,
            0.0, 0.6,  0.2, 0.6,  0.3295, 0.4424,  0.5703, 0.5,  0.7887, 0.4847,  1.0, 0.6,
            0.0, 0.8,  0.2414, 0.7926,  0.0418, 0.7303,  0.5952, 0.4688,  0.9433, 0.6929,  1.0, 0.8,
            0.0, 1.0,  0.2, 1.0,  0.4, 1.0,  0.6, 1.0,  0.8, 1.0,  1.0, 1.0,
        ],
        [
            0.0, 0.0,  0.2, 0.0,  0.4, 0.0,  0.7465, -0.0935,  0.9702, -0.0872,  1.5935, -0.0308,
            -0.1675, 0.2878,  0.5414, 0.2825,  0.5952, 0.0728,  0.7823, 0.0815,  0.9318, 0.301,  1.1369, 0.3756,
            0.0, 0.4,  0.2881, 0.4479,  0.7823, 0.3087,  0.8363, 0.3661,  0.9514, 0.4305,  1.1514, 0.4424,
            0.0, 0.6,  0.177, 0.6,  0.4, 0.4775,  0.5703, 0.5,  0.7887, 0.4847,  1.0, 0.6,
            0.0, 0.8,  0.2414, 0.7926,  0.1499, 0.7324,  0.5952, 0.5623,  0.9433, 0.6929,  1.0, 0.8,
            0.0, 1.0,  0.2, 1.0,  0.4, 1.0,  0.6, 1.0,  0.8, 1.0,  1.0, 1.0,
        ],
    ),
    (
        [
            -0.2351, -0.0967,  0.2135, -0.1414,  0.9221, -0.0908,  0.9221, -0.0685,  1.3027, 0.0253,  1.2351, 0.1786,
            -0.3768, 0.1851,  0.2, 0.2,  0.6615, 0.3146,  0.9543, 0.0,  0.6969, 0.1911,  1.0, 0.2,
            0.0, 0.4,  0.2, 0.4,  0.0776, 0.2318,  0.6, 0.4,  0.6615, 0.3851,  1.0, 0.4,
            0.0, 0.6,  0.1291, 0.6,  0.4, 0.6,  0.4, 0.4304,  0.4264, 0.5792,  1.2029, 0.8188,
            -0.1192, 1.0,  0.6, 0.8,  0.4264, 0.8104,  0.6, 0.8,  0.8, 0.8,  1.0, 0.8,
            0.0, 1.0,  0.0776, 1.0283,  0.4, 1.0,  0.6, 1.0,  0.8, 1.0,  1.1868, 1.0283,
        ],
        [
            -0.2351, -0.0967,  0.2135, -0.1414,  0.9221, -0.0908,  0.9221, -0.0685,  1.3027, 0.0253,  1.2351, 0.1786,
            -0.3768, 0.1851,  0.1839, 0.2,  0.7034, 0.2952,  0.9543, 0.0,  0.7775, 0.3339,  1.0, 0.2,
            0.0, 0.4,  0.0357, 0.5369,  0.0776, 0.2318,  0.6, 0.4,  0.6615, 0.3851,  1.0, 0.4,
            0.0, 0.6,  0.2, 0.6878,  0.4, 0.6,  0.5, 0.5896,  0.6454, 0.6878,  1.2029, 0.8188,
            -0.1192, 1.0,  0.6193, 0.9027,  0.4264, 0.8104,  0.6, 0.8,  0.8, 0.8,  1.0, 0.8,
            0.0, 1.0,  0.0776, 1.0283,  0.4, 1.0,  0.6, 1.0,  0.8, 1.0,  1.1868, 1.0283,
        ],
    ),
];

pub struct MeshModelSpec {
    pub matrix: [f32; 16],
    pub parent: Option<usize>,
    pub period: f64,
}

#[rustfmt::skip]
pub const MESH_MODELS: [MeshModelSpec; 3] = [
    MeshModelSpec {
        matrix: [1.4, 0.0, 0.0, 0.0,  0.0, 1.4, 0.0, 0.0,  0.0, 0.0, 1.0, 0.0,  0.0, 0.0, 0.0, 1.0],
        parent: None,
        period: 120.0,
    },
    MeshModelSpec {
        matrix: [0.7, 0.0, 0.0, 0.0,  0.0, 0.7, 0.0, 0.0,  0.0, 0.0, 1.0, 0.0,  -0.25, 0.15, 0.0, 1.0],
        parent: None,
        period: 70.0,
    },
    MeshModelSpec {
        matrix: [0.7, 0.0, 0.0, 0.0,  0.0, 0.7, 0.0, 0.0,  0.0, 0.0, 1.0, 0.0,  0.7, 0.7, 0.0, 1.0],
        parent: Some(0),
        period: 90.0,
    },
];

pub fn m4_mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut out = [0.0_f32; 16];
    for c in 0..4 {
        let i = c * 4;
        let b0 = b[i];
        let b1 = b[i + 1];
        let b2 = b[i + 2];
        let b3 = b[i + 3];
        out[i] = a[0] * b0 + a[4] * b1 + a[8] * b2 + a[12] * b3;
        out[i + 1] = a[1] * b0 + a[5] * b1 + a[9] * b2 + a[13] * b3;
        out[i + 2] = a[2] * b0 + a[6] * b1 + a[10] * b2 + a[14] * b3;
        out[i + 3] = a[3] * b0 + a[7] * b1 + a[11] * b2 + a[15] * b3;
    }
    out
}

fn mesh_fill_rot(angle: f64) -> [f32; 16] {
    let c = angle.cos() as f32;
    let s = angle.sin() as f32;
    [
        c, -s, 0.0, 0.0, s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

pub fn mesh_instance_matrix(index: usize, time: f64, aspect: f64, power: [f64; 4]) -> [f32; 16] {
    let model = &MESH_MODELS[index];
    let angle = TWO_PI * time;
    let m_val = power[0] + (power[1] - power[0]) * 0.1;
    let s = 1.0 + m_val * m_val * 0.33;
    let vx = (if aspect >= 1.0 { s } else { s / aspect }) as f32;
    let vy = (if aspect >= 1.0 { s * aspect } else { s }) as f32;

    let mut cur = [0.0_f32; 16];
    cur[0] = vx;
    cur[5] = vy;
    cur[10] = 1.0;
    cur[15] = 1.0;

    if let Some(parent_idx) = model.parent {
        cur = m4_mul(&cur, &mesh_fill_rot(angle / MESH_MODELS[parent_idx].period));
    }
    let next = m4_mul(&cur, &model.matrix);
    m4_mul(&next, &mesh_fill_rot(angle / model.period))
}

fn mesh_bezier(t: f64, a: f64, b: f64) -> f64 {
    let u = 1.0 - t;
    3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
}

pub fn mesh_cubic_solve(x: f64, p1x: f64, p1y: f64, p2x: f64, p2y: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let mut t = x;
    for _ in 0..8 {
        let cx = mesh_bezier(t, p1x, p2x) - x;
        let u = 1.0 - t;
        let dx = 3.0 * u * u * p1x + 6.0 * u * t * (p2x - p1x) + 3.0 * t * t * (1.0 - p2x);
        if cx.abs() < 1e-5 || dx == 0.0 {
            break;
        }
        t = (t - cx / dx).clamp(0.0, 1.0);
    }
    mesh_bezier(t, p1y, p2y)
}

pub fn mesh_ease_in_out(x: f64) -> f64 {
    mesh_cubic_solve(x, 0.42, 0.0, 0.58, 1.0)
}

pub fn mesh_target_blur_radius(landscape: bool, exciting: bool) -> f64 {
    if landscape {
        if exciting { 120.0 } else { 200.0 }
    } else if exciting {
        85.0
    } else {
        160.0
    }
}

pub fn mesh_target_saturation(landscape: bool, exciting: bool) -> f64 {
    if landscape {
        if exciting { 2.4 } else { 2.9 }
    } else if exciting {
        2.0
    } else {
        2.4
    }
}

pub fn subdivide_control_mesh(points: &[[f64; 2]], n: usize) -> Vec<[f64; 2]> {
    let stride = 2 * n + 1;
    let at = |x: usize, y: usize| -> [f64; 2] { points[y * (n + 1) + x] };
    let face = |x: usize, y: usize| -> [f64; 2] {
        let a = at(x, y);
        let b = at(x + 1, y);
        let c = at(x, y + 1);
        let d = at(x + 1, y + 1);
        [
            (a[0] + b[0] + c[0] + d[0]) * 0.25,
            (a[1] + b[1] + c[1] + d[1]) * 0.25,
        ]
    };

    let mut out = vec![[0.0_f64; 2]; stride * stride];

    for y in 0..n {
        for x in 0..n {
            out[(2 * y + 1) * stride + 2 * x + 1] = face(x, y);
        }
    }

    for y in 0..=n {
        for x in 0..n {
            let a = at(x, y);
            let b = at(x + 1, y);
            let sx = a[0] + b[0];
            let sy = a[1] + b[1];
            if y == 0 || y == n {
                out[2 * y * stride + 2 * x + 1] = [sx * 0.5, sy * 0.5];
            } else {
                let f0 = face(x, y - 1);
                let f1 = face(x, y);
                out[2 * y * stride + 2 * x + 1] =
                    [(sx + f0[0] + f1[0]) * 0.25, (sy + f0[1] + f1[1]) * 0.25];
            }
        }
    }

    for y in 0..n {
        for x in 0..=n {
            let a = at(x, y);
            let b = at(x, y + 1);
            let sx = a[0] + b[0];
            let sy = a[1] + b[1];
            if x == 0 || x == n {
                out[(2 * y + 1) * stride + 2 * x] = [sx * 0.5, sy * 0.5];
            } else {
                let f0 = face(x - 1, y);
                let f1 = face(x, y);
                out[(2 * y + 1) * stride + 2 * x] =
                    [(sx + f0[0] + f1[0]) * 0.25, (sy + f0[1] + f1[1]) * 0.25];
            }
        }
    }

    for y in 0..=n {
        for x in 0..=n {
            let p = at(x, y);
            let border_y = y == 0 || y == n;
            let border_x = x == 0 || x == n;
            let v = if border_y && border_x {
                [p[0], p[1]]
            } else if border_y {
                let prev = at(x - 1, y);
                let next = at(x + 1, y);
                [
                    (prev[0] + 6.0 * p[0] + next[0]) * 0.125,
                    (prev[1] + 6.0 * p[1] + next[1]) * 0.125,
                ]
            } else if border_x {
                let prev = at(x, y - 1);
                let next = at(x, y + 1);
                [
                    (prev[0] + 6.0 * p[0] + next[0]) * 0.125,
                    (prev[1] + 6.0 * p[1] + next[1]) * 0.125,
                ]
            } else {
                let f00 = face(x - 1, y - 1);
                let f10 = face(x, y - 1);
                let f01 = face(x - 1, y);
                let f11 = face(x, y);
                let fx = (f00[0] + f10[0] + f01[0] + f11[0]) * 0.25;
                let fy = (f00[1] + f10[1] + f01[1] + f11[1]) * 0.25;
                let e_l = at(x - 1, y);
                let e_r = at(x + 1, y);
                let e_t = at(x, y - 1);
                let e_b = at(x, y + 1);
                let ex = (e_l[0] + e_r[0] + e_t[0] + e_b[0]) * 0.25;
                let ey = (e_l[1] + e_r[1] + e_t[1] + e_b[1]) * 0.25;
                [(fx + ex + 2.0 * p[0]) * 0.25, (fy + ey + 2.0 * p[1]) * 0.25]
            };
            out[2 * y * stride + 2 * x] = v;
        }
    }

    out
}

#[derive(Debug, Clone, PartialEq)]
pub struct PinchMeshGeometry {
    pub vertices: Vec<f32>,
    pub indices: Vec<u16>,
    pub grid_width: usize,
}

pub fn make_pinch_mesh(landscape: bool, strength: f64, preset_idx: usize) -> PinchMeshGeometry {
    let idx = preset_idx % 5;
    let cells = if landscape { 8usize } else { 5usize };
    let s = strength.clamp(0.0, 1.0);

    let (from_slice, to_slice): (&[f32], &[f32]) = if landscape {
        (&MESH_LANDSCAPE_BASE_FROM, &MESH_LANDSCAPE_PRESETS_TO[idx])
    } else {
        (&MESH_PORTRAIT_PRESETS[idx].0, &MESH_PORTRAIT_PRESETS[idx].1)
    };

    let build_control_points = |data: &[f32]| -> Vec<[f64; 2]> {
        let count = (cells + 1) * (cells + 1);
        let mut result = Vec::with_capacity(count);
        for k in 0..count {
            let fx = (k % (cells + 1)) as f64 / cells as f64;
            let fy = (k / (cells + 1)) as f64 / cells as f64;
            let px = data[2 * k] as f64;
            let py = data[2 * k + 1] as f64;
            result.push([
                (fx + (px - fx) * s) * 2.0 - 1.0,
                (fy + (py - fy) * s) * 2.0 - 1.0,
            ]);
        }
        result
    };

    let mut from = build_control_points(from_slice);
    let mut to = build_control_points(to_slice);
    let mut n = cells;
    for _ in 0..2 {
        from = subdivide_control_mesh(&from, n);
        to = subdivide_control_mesh(&to, n);
        n *= 2;
    }

    let width = n + 1;
    let count = width * width;
    let mut vertices = vec![0.0_f32; count * 6];
    for k in 0..count {
        let o = k * 6;
        vertices[o] = ((k % width) as f64 / n as f64) as f32;
        vertices[o + 1] = ((k / width) as f64 / n as f64) as f32;
        vertices[o + 2] = from[k][0] as f32;
        vertices[o + 3] = from[k][1] as f32;
        vertices[o + 4] = to[k][0] as f32;
        vertices[o + 5] = to[k][1] as f32;
    }

    let mut indices = Vec::with_capacity(n * n * 6);
    for j in 0..n {
        for i in 0..n {
            let a = (j * width + i) as u16;
            let b = a + 1;
            let d = a + width as u16;
            let c = d + 1;
            indices.push(a);
            indices.push(c);
            indices.push(d);
            indices.push(a);
            indices.push(b);
            indices.push(c);
        }
    }

    PinchMeshGeometry {
        vertices,
        indices,
        grid_width: width,
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SpectrumState {
    pub levels: [f64; 4],
    pub smoothed: [f64; 4],
    pub power: [f64; 4],
}

pub fn update_spectrum_power(state: &mut SpectrumState, energy: [f64; 4], dt: f64, intensity: f64) {
    let frames = dt.max(0.0) * 60.0;
    let d0 = (1.0_f64 - 1.0 / 50.0).powf(frames);
    let d1 = (1.0_f64 - 1.0 / 100.0).powf(frames);
    let d2 = (1.0_f64 - 1.0 / 1000.0).powf(frames);
    let i0 = energy[0].clamp(0.0, 1.0);
    let i1 = energy[1].clamp(0.0, 1.0);
    let i2 = energy[3].clamp(0.0, 1.0);
    let i3 = energy[2].clamp(0.0, 1.0);

    state.levels[0] = (state.levels[0] * d0).max(i0);
    state.levels[1] = (state.levels[1] * d1).max(i1);
    state.levels[2] = (state.levels[2] * d2).max(i2);
    state.levels[3] = i3;

    let k = 1.0 - 0.5_f64.powf(frames);
    for i in 0..4 {
        state.smoothed[i] += (state.levels[i] - state.smoothed[i]) * k;
        let x = (state.smoothed[i] * intensity).clamp(0.0, 1.0);
        state.power[i] = x * x * x * (x * (x * 6.0 - 15.0) + 10.0);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeshPostParams {
    pub brightness: f64,
    pub saturate: f64,
    pub pre_saturate: f64,
    pub contrast: f64,
    pub hue_rotate: f64,
    pub opacity: f64,
    pub black_scrim: f64,
    pub white_scrim: f64,
    pub blur_scale: f64,
    pub pinch_strength: f64,
    pub mesh_warp_time_scale: f64,
}

impl Default for MeshPostParams {
    fn default() -> Self {
        Self {
            brightness: MESH_DEFAULT_BRIGHTNESS,
            saturate: MESH_DEFAULT_SATURATE,
            pre_saturate: 1.0,
            contrast: MESH_DEFAULT_CONTRAST,
            hue_rotate: 0.0,
            opacity: 1.0,
            black_scrim: MESH_DEFAULT_BLACK_SCRIM,
            white_scrim: MESH_DEFAULT_WHITE_SCRIM,
            blur_scale: 1.0,
            pinch_strength: 1.0,
            mesh_warp_time_scale: 1.0,
        }
    }
}

pub fn parse_post_process(css_value: &str) -> MeshPostParams {
    let mut out = MeshPostParams::default();
    let trimmed = css_value.trim();
    if trimmed.is_empty() {
        return out;
    }

    let mut rest = trimmed;
    while let Some(open) = rest.find('(') {
        let fn_name = rest[..open]
            .split_whitespace()
            .last()
            .unwrap_or("")
            .to_ascii_lowercase();
        let after_open = &rest[open + 1..];
        let Some(close) = after_open.find(')') else {
            break;
        };
        let raw = after_open[..close].trim();
        let num_str = raw
            .trim_end_matches("rad")
            .trim_end_matches("deg")
            .trim_end_matches('%')
            .trim();
        if let Ok(num) = num_str.parse::<f64>() {
            if num.is_finite() {
                let val = if raw.ends_with('%') { num * 0.01 } else { num };
                match fn_name.as_str() {
                    "brightness" => out.brightness = val,
                    "saturate" => out.saturate = val,
                    "pre-saturate" => out.pre_saturate = val,
                    "contrast" => out.contrast = val,
                    "opacity" => out.opacity = val,
                    "black-scrim" => out.black_scrim = val,
                    "white-scrim" => out.white_scrim = val,
                    "blur-scale" => out.blur_scale = val,
                    "pinch-strength" => out.pinch_strength = val,
                    "mesh-warp-timescale" => out.mesh_warp_time_scale = val,
                    "hue-rotate" => {
                        out.hue_rotate = if raw.ends_with("rad") {
                            num
                        } else {
                            num * DEG_TO_RAD
                        };
                    }
                    _ => {}
                }
            }
        }
        rest = &after_open[close + 1..];
    }
    out
}

pub fn compute_mesh_sizes(
    css_w: f64,
    css_h: f64,
    dpr: f64,
    lightweight: bool,
) -> (u32, u32, u32, u32) {
    let scale = (if lightweight {
        MESH_RENDER_SCALE_LIGHTWEIGHT
    } else {
        MESH_RENDER_SCALE
    }) * dpr;
    let cw = (css_w * scale).round().max(1.0) as u32;
    let ch = (css_h * scale).round().max(1.0) as u32;
    let rw = (cw / MESH_BLUR_DOWNSAMPLE).max(1);
    let rh = (ch / MESH_BLUR_DOWNSAMPLE).max(1);
    (cw, ch, rw, rh)
}

#[derive(Debug, Clone, Default)]
pub struct MeshPipelineState {
    pub mesh_time: f64,
    pub pinch_progress: f64,
    pub blur_radius: f64,
    pub saturation: f64,
    pub initialised: bool,
    pub spectrum: SpectrumState,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeshFrameUniforms {
    pub models: [[f32; 16]; 3],
    pub mix: f32,
    pub black_scrim: f32,
    pub instance_step: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub blur_sigma: f32,
    pub blur_radius: i32,
    pub pinch_mix: f32,
    pub warp_mix: f32,
    pub white_scrim: f32,
    pub brightness: f32,
    pub grade: f32,
    pub dither_step: f32,
    pub hue_rotate: f32,
    pub opacity: f32,
}

#[allow(clippy::too_many_arguments)]
pub fn step_mesh_frame(
    state: &mut MeshPipelineState,
    post: &MeshPostParams,
    canvas_w: u32,
    canvas_h: u32,
    css_w: f64,
    dt_sec: f64,
    is_lightweight: bool,
    reduced_motion: bool,
    artwork_transition_progress: f64,
    audio_energy: [f64; 4],
) -> MeshFrameUniforms {
    let landscape = canvas_w > canvas_h;
    let dt = if dt_sec > 0.0 { dt_sec } else { 1.0 / 30.0 };
    let speed = post.mesh_warp_time_scale;
    let reduced = if reduced_motion { 0.1 } else { 1.0 };

    if !is_lightweight {
        state.mesh_time += dt * reduced * speed;
    }

    let exciting = !is_lightweight;
    update_spectrum_power(
        &mut state.spectrum,
        audio_energy,
        dt,
        if exciting { 1.0 } else { 0.2 },
    );

    let rate = dt / (MESH_TRANSITION_DURATION * 0.5);
    let strength = post.pinch_strength.clamp(0.0, 1.0);
    let pinching = exciting && strength > 0.0;
    state.pinch_progress = if pinching {
        1.0_f64.min(state.pinch_progress + rate)
    } else {
        0.0_f64.max(state.pinch_progress - rate)
    };

    let blur_target = mesh_target_blur_radius(landscape, exciting) * post.blur_scale;
    let sat_target = mesh_target_saturation(landscape, exciting) * post.saturate;

    if !state.initialised {
        state.blur_radius = blur_target;
        state.saturation = sat_target;
        state.initialised = true;
    } else {
        let step = MESH_BLUR_RADIUS_POINTS_PER_SECOND * dt * post.blur_scale.max(0.25);
        state.blur_radius += (blur_target - state.blur_radius).clamp(-step, step);
        state.saturation += (sat_target - state.saturation) * rate.min(1.0);
    }

    let aspect = canvas_w as f64 / canvas_h.max(1) as f64;
    let models = [
        mesh_instance_matrix(0, state.mesh_time, aspect, state.spectrum.power),
        mesh_instance_matrix(1, state.mesh_time, aspect, state.spectrum.power),
        mesh_instance_matrix(2, state.mesh_time, aspect, state.spectrum.power),
    ];

    let pixel_scale = canvas_w as f64 / css_w.max(1.0);
    let sigma_key =
        ((state.blur_radius * pixel_scale / MESH_BLUR_DOWNSAMPLE as f64) * 2.0).round() as i32;
    let (blur_sigma, blur_radius) = if sigma_key >= 1 {
        let sigma = sigma_key as f64 / 2.0;
        let radius = ((3.0 * sigma).ceil() as i32).clamp(1, MESH_MAX_BLUR_RADIUS);
        (sigma as f32, radius)
    } else {
        (0.0, 0)
    };

    let mix = if artwork_transition_progress < 1.0 {
        mesh_ease_in_out(artwork_transition_progress) as f32
    } else {
        1.0
    };

    MeshFrameUniforms {
        models,
        mix,
        black_scrim: post.black_scrim as f32,
        instance_step: MESH_INSTANCE_SCRIM_STEP as f32,
        contrast: (post.contrast * (1.0 + state.spectrum.power[0] * 0.076)) as f32,
        saturation: (state.saturation + state.spectrum.power[2] * 0.166) as f32,
        blur_sigma,
        blur_radius,
        pinch_mix: mesh_ease_in_out(state.pinch_progress) as f32,
        warp_mix: (((state.mesh_time / MESH_WARP_PERIOD_DIVISOR).sin() + 1.0) * 0.5) as f32,
        white_scrim: post.white_scrim as f32,
        brightness: post.brightness as f32,
        grade: 1.0,
        dither_step: 1.0 / 255.0,
        hue_rotate: post.hue_rotate as f32,
        opacity: post.opacity as f32,
    }
}
