use std::cell::RefCell;

use wasm_bindgen::JsValue;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Blob, BlobPropertyBag, HtmlAudioElement, SpeechSynthesisUtterance, Url};

macro_rules! audio_table {
    ($( $key:literal => $path:literal ),* $(,)?) => {
        fn audio_bytes(key: &str) -> Option<&'static [u8]> {
            match key {
                $( $key => Some(include_bytes!($path)), )*
                _ => None,
            }
        }
    };
}

audio_table! {
    "audio/py_01.mp3" => "../../../assets/audio/py_01.mp3",
    "audio/py_02.mp3" => "../../../assets/audio/py_02.mp3",
    "audio/py_03.mp3" => "../../../assets/audio/py_03.mp3",
    "audio/py_04.mp3" => "../../../assets/audio/py_04.mp3",
    "audio/py_05.mp3" => "../../../assets/audio/py_05.mp3",
    "audio/py_06.mp3" => "../../../assets/audio/py_06.mp3",
    "audio/py_13.mp3" => "../../../assets/audio/py_13.mp3",
    "audio/py_14.mp3" => "../../../assets/audio/py_14.mp3",
    "audio/py_17.mp3" => "../../../assets/audio/py_17.mp3",
    "audio/py_18.mp3" => "../../../assets/audio/py_18.mp3",
    "audio/zh_01.mp3" => "../../../assets/audio/zh_01.mp3",
    "audio/zh_02.mp3" => "../../../assets/audio/zh_02.mp3",
    "audio/zh_03.mp3" => "../../../assets/audio/zh_03.mp3",
    "audio/zh_04.mp3" => "../../../assets/audio/zh_04.mp3",
    "audio/zh_05.mp3" => "../../../assets/audio/zh_05.mp3",
    "audio/zh_06.mp3" => "../../../assets/audio/zh_06.mp3",
    "audio/zh_13.mp3" => "../../../assets/audio/zh_13.mp3",
    "audio/zh_15.mp3" => "../../../assets/audio/zh_15.mp3",
    "audio/zh_16.mp3" => "../../../assets/audio/zh_16.mp3",
    "audio/zh_17.mp3" => "../../../assets/audio/zh_17.mp3",
    "audio/en_01.mp3" => "../../../assets/audio/en_01.mp3",
    "audio/en_02.mp3" => "../../../assets/audio/en_02.mp3",
    "audio/en_03.mp3" => "../../../assets/audio/en_03.mp3",
    "audio/en_04.mp3" => "../../../assets/audio/en_04.mp3",
    "audio/en_05.mp3" => "../../../assets/audio/en_05.mp3",
    "audio/en_06.mp3" => "../../../assets/audio/en_06.mp3",
    "audio/en_13.mp3" => "../../../assets/audio/en_13.mp3",
    "audio/en_14.mp3" => "../../../assets/audio/en_14.mp3",
    "audio/en_17.mp3" => "../../../assets/audio/en_17.mp3",
    "audio/en_18.mp3" => "../../../assets/audio/en_18.mp3",
    "audio/ma_01.mp3" => "../../../assets/audio/ma_01.mp3",
    "audio/ma_02.mp3" => "../../../assets/audio/ma_02.mp3",
    "audio/ma_03.mp3" => "../../../assets/audio/ma_03.mp3",
    "audio/ma_04.mp3" => "../../../assets/audio/ma_04.mp3",
    "audio/ma_05.mp3" => "../../../assets/audio/ma_05.mp3",
    "audio/ma_06.mp3" => "../../../assets/audio/ma_06.mp3",
    "audio/ma_13.mp3" => "../../../assets/audio/ma_13.mp3",
    "audio/ma_15.mp3" => "../../../assets/audio/ma_15.mp3",
    "audio/ma_16.mp3" => "../../../assets/audio/ma_16.mp3",
    "audio/ma_17.mp3" => "../../../assets/audio/ma_17.mp3",
    "audio/py_07.mp3" => "../../../assets/audio/py_07.mp3",
    "audio/py_08.mp3" => "../../../assets/audio/py_08.mp3",
    "audio/py_09.mp3" => "../../../assets/audio/py_09.mp3",
    "audio/py_10.mp3" => "../../../assets/audio/py_10.mp3",
    "audio/py_11.mp3" => "../../../assets/audio/py_11.mp3",
    "audio/py_12.mp3" => "../../../assets/audio/py_12.mp3",
    "audio/py_15.mp3" => "../../../assets/audio/py_15.mp3",
    "audio/py_16.mp3" => "../../../assets/audio/py_16.mp3",
    "audio/py_19.mp3" => "../../../assets/audio/py_19.mp3",
    "audio/py_20.mp3" => "../../../assets/audio/py_20.mp3",
    "audio/zh_07.mp3" => "../../../assets/audio/zh_07.mp3",
    "audio/zh_08.mp3" => "../../../assets/audio/zh_08.mp3",
    "audio/zh_09.mp3" => "../../../assets/audio/zh_09.mp3",
    "audio/zh_10.mp3" => "../../../assets/audio/zh_10.mp3",
    "audio/zh_11.mp3" => "../../../assets/audio/zh_11.mp3",
    "audio/zh_12.mp3" => "../../../assets/audio/zh_12.mp3",
    "audio/zh_14.mp3" => "../../../assets/audio/zh_14.mp3",
    "audio/zh_18.mp3" => "../../../assets/audio/zh_18.mp3",
    "audio/zh_19.mp3" => "../../../assets/audio/zh_19.mp3",
    "audio/zh_20.mp3" => "../../../assets/audio/zh_20.mp3",
    "audio/en_07.mp3" => "../../../assets/audio/en_07.mp3",
    "audio/en_08.mp3" => "../../../assets/audio/en_08.mp3",
    "audio/en_09.mp3" => "../../../assets/audio/en_09.mp3",
    "audio/en_10.mp3" => "../../../assets/audio/en_10.mp3",
    "audio/en_11.mp3" => "../../../assets/audio/en_11.mp3",
    "audio/en_12.mp3" => "../../../assets/audio/en_12.mp3",
    "audio/en_15.mp3" => "../../../assets/audio/en_15.mp3",
    "audio/en_16.mp3" => "../../../assets/audio/en_16.mp3",
    "audio/en_19.mp3" => "../../../assets/audio/en_19.mp3",
    "audio/en_20.mp3" => "../../../assets/audio/en_20.mp3",
    "audio/ma_07.mp3" => "../../../assets/audio/ma_07.mp3",
    "audio/ma_08.mp3" => "../../../assets/audio/ma_08.mp3",
    "audio/ma_09.mp3" => "../../../assets/audio/ma_09.mp3",
    "audio/ma_10.mp3" => "../../../assets/audio/ma_10.mp3",
    "audio/ma_11.mp3" => "../../../assets/audio/ma_11.mp3",
    "audio/ma_12.mp3" => "../../../assets/audio/ma_12.mp3",
    "audio/ma_14.mp3" => "../../../assets/audio/ma_14.mp3",
    "audio/ma_18.mp3" => "../../../assets/audio/ma_18.mp3",
    "audio/ma_19.mp3" => "../../../assets/audio/ma_19.mp3",
    "audio/ma_20.mp3" => "../../../assets/audio/ma_20.mp3",
    "audio/g1s2_py_01.mp3" => "../../../assets/audio/g1s2_py_01.mp3",
    "audio/g1s2_py_02.mp3" => "../../../assets/audio/g1s2_py_02.mp3",
    "audio/g1s2_py_03.mp3" => "../../../assets/audio/g1s2_py_03.mp3",
    "audio/g1s2_py_04.mp3" => "../../../assets/audio/g1s2_py_04.mp3",
    "audio/g1s2_py_05.mp3" => "../../../assets/audio/g1s2_py_05.mp3",
    "audio/g1s2_py_06.mp3" => "../../../assets/audio/g1s2_py_06.mp3",
    "audio/g1s2_py_13.mp3" => "../../../assets/audio/g1s2_py_13.mp3",
    "audio/g1s2_py_14.mp3" => "../../../assets/audio/g1s2_py_14.mp3",
    "audio/g1s2_py_17.mp3" => "../../../assets/audio/g1s2_py_17.mp3",
    "audio/g1s2_py_18.mp3" => "../../../assets/audio/g1s2_py_18.mp3",
    "audio/g1s2_py_07.mp3" => "../../../assets/audio/g1s2_py_07.mp3",
    "audio/g1s2_py_08.mp3" => "../../../assets/audio/g1s2_py_08.mp3",
    "audio/g1s2_py_09.mp3" => "../../../assets/audio/g1s2_py_09.mp3",
    "audio/g1s2_py_10.mp3" => "../../../assets/audio/g1s2_py_10.mp3",
    "audio/g1s2_py_11.mp3" => "../../../assets/audio/g1s2_py_11.mp3",
    "audio/g1s2_py_12.mp3" => "../../../assets/audio/g1s2_py_12.mp3",
    "audio/g1s2_py_15.mp3" => "../../../assets/audio/g1s2_py_15.mp3",
    "audio/g1s2_py_16.mp3" => "../../../assets/audio/g1s2_py_16.mp3",
    "audio/g1s2_py_19.mp3" => "../../../assets/audio/g1s2_py_19.mp3",
    "audio/g1s2_py_20.mp3" => "../../../assets/audio/g1s2_py_20.mp3",
    "audio/g1s2_zh_01.mp3" => "../../../assets/audio/g1s2_zh_01.mp3",
    "audio/g1s2_zh_02.mp3" => "../../../assets/audio/g1s2_zh_02.mp3",
    "audio/g1s2_zh_03.mp3" => "../../../assets/audio/g1s2_zh_03.mp3",
    "audio/g1s2_zh_04.mp3" => "../../../assets/audio/g1s2_zh_04.mp3",
    "audio/g1s2_zh_05.mp3" => "../../../assets/audio/g1s2_zh_05.mp3",
    "audio/g1s2_zh_06.mp3" => "../../../assets/audio/g1s2_zh_06.mp3",
    "audio/g1s2_zh_13.mp3" => "../../../assets/audio/g1s2_zh_13.mp3",
    "audio/g1s2_zh_15.mp3" => "../../../assets/audio/g1s2_zh_15.mp3",
    "audio/g1s2_zh_16.mp3" => "../../../assets/audio/g1s2_zh_16.mp3",
    "audio/g1s2_zh_17.mp3" => "../../../assets/audio/g1s2_zh_17.mp3",
    "audio/g1s2_zh_07.mp3" => "../../../assets/audio/g1s2_zh_07.mp3",
    "audio/g1s2_zh_08.mp3" => "../../../assets/audio/g1s2_zh_08.mp3",
    "audio/g1s2_zh_09.mp3" => "../../../assets/audio/g1s2_zh_09.mp3",
    "audio/g1s2_zh_10.mp3" => "../../../assets/audio/g1s2_zh_10.mp3",
    "audio/g1s2_zh_11.mp3" => "../../../assets/audio/g1s2_zh_11.mp3",
    "audio/g1s2_zh_12.mp3" => "../../../assets/audio/g1s2_zh_12.mp3",
    "audio/g1s2_zh_14.mp3" => "../../../assets/audio/g1s2_zh_14.mp3",
    "audio/g1s2_zh_18.mp3" => "../../../assets/audio/g1s2_zh_18.mp3",
    "audio/g1s2_zh_19.mp3" => "../../../assets/audio/g1s2_zh_19.mp3",
    "audio/g1s2_zh_20.mp3" => "../../../assets/audio/g1s2_zh_20.mp3",
    "audio/g1s2_en_01.mp3" => "../../../assets/audio/g1s2_en_01.mp3",
    "audio/g1s2_en_02.mp3" => "../../../assets/audio/g1s2_en_02.mp3",
    "audio/g1s2_en_03.mp3" => "../../../assets/audio/g1s2_en_03.mp3",
    "audio/g1s2_en_04.mp3" => "../../../assets/audio/g1s2_en_04.mp3",
    "audio/g1s2_en_05.mp3" => "../../../assets/audio/g1s2_en_05.mp3",
    "audio/g1s2_en_06.mp3" => "../../../assets/audio/g1s2_en_06.mp3",
    "audio/g1s2_en_13.mp3" => "../../../assets/audio/g1s2_en_13.mp3",
    "audio/g1s2_en_14.mp3" => "../../../assets/audio/g1s2_en_14.mp3",
    "audio/g1s2_en_17.mp3" => "../../../assets/audio/g1s2_en_17.mp3",
    "audio/g1s2_en_18.mp3" => "../../../assets/audio/g1s2_en_18.mp3",
    "audio/g1s2_en_07.mp3" => "../../../assets/audio/g1s2_en_07.mp3",
    "audio/g1s2_en_08.mp3" => "../../../assets/audio/g1s2_en_08.mp3",
    "audio/g1s2_en_09.mp3" => "../../../assets/audio/g1s2_en_09.mp3",
    "audio/g1s2_en_10.mp3" => "../../../assets/audio/g1s2_en_10.mp3",
    "audio/g1s2_en_11.mp3" => "../../../assets/audio/g1s2_en_11.mp3",
    "audio/g1s2_en_12.mp3" => "../../../assets/audio/g1s2_en_12.mp3",
    "audio/g1s2_en_15.mp3" => "../../../assets/audio/g1s2_en_15.mp3",
    "audio/g1s2_en_16.mp3" => "../../../assets/audio/g1s2_en_16.mp3",
    "audio/g1s2_en_19.mp3" => "../../../assets/audio/g1s2_en_19.mp3",
    "audio/g1s2_en_20.mp3" => "../../../assets/audio/g1s2_en_20.mp3",
    "audio/g1s2_ma_01.mp3" => "../../../assets/audio/g1s2_ma_01.mp3",
    "audio/g1s2_ma_02.mp3" => "../../../assets/audio/g1s2_ma_02.mp3",
    "audio/g1s2_ma_03.mp3" => "../../../assets/audio/g1s2_ma_03.mp3",
    "audio/g1s2_ma_04.mp3" => "../../../assets/audio/g1s2_ma_04.mp3",
    "audio/g1s2_ma_05.mp3" => "../../../assets/audio/g1s2_ma_05.mp3",
    "audio/g1s2_ma_06.mp3" => "../../../assets/audio/g1s2_ma_06.mp3",
    "audio/g1s2_ma_13.mp3" => "../../../assets/audio/g1s2_ma_13.mp3",
    "audio/g1s2_ma_15.mp3" => "../../../assets/audio/g1s2_ma_15.mp3",
    "audio/g1s2_ma_16.mp3" => "../../../assets/audio/g1s2_ma_16.mp3",
    "audio/g1s2_ma_17.mp3" => "../../../assets/audio/g1s2_ma_17.mp3",
    "audio/g1s2_ma_07.mp3" => "../../../assets/audio/g1s2_ma_07.mp3",
    "audio/g1s2_ma_08.mp3" => "../../../assets/audio/g1s2_ma_08.mp3",
    "audio/g1s2_ma_09.mp3" => "../../../assets/audio/g1s2_ma_09.mp3",
    "audio/g1s2_ma_10.mp3" => "../../../assets/audio/g1s2_ma_10.mp3",
    "audio/g1s2_ma_11.mp3" => "../../../assets/audio/g1s2_ma_11.mp3",
    "audio/g1s2_ma_12.mp3" => "../../../assets/audio/g1s2_ma_12.mp3",
    "audio/g1s2_ma_14.mp3" => "../../../assets/audio/g1s2_ma_14.mp3",
    "audio/g1s2_ma_18.mp3" => "../../../assets/audio/g1s2_ma_18.mp3",
    "audio/g1s2_ma_19.mp3" => "../../../assets/audio/g1s2_ma_19.mp3",
    "audio/g1s2_ma_20.mp3" => "../../../assets/audio/g1s2_ma_20.mp3",
    "audio/g2s1_py_01.mp3" => "../../../assets/audio/g2s1_py_01.mp3",
    "audio/g2s1_py_02.mp3" => "../../../assets/audio/g2s1_py_02.mp3",
    "audio/g2s1_py_03.mp3" => "../../../assets/audio/g2s1_py_03.mp3",
    "audio/g2s1_py_04.mp3" => "../../../assets/audio/g2s1_py_04.mp3",
    "audio/g2s1_py_05.mp3" => "../../../assets/audio/g2s1_py_05.mp3",
    "audio/g2s1_py_06.mp3" => "../../../assets/audio/g2s1_py_06.mp3",
    "audio/g2s1_py_13.mp3" => "../../../assets/audio/g2s1_py_13.mp3",
    "audio/g2s1_py_14.mp3" => "../../../assets/audio/g2s1_py_14.mp3",
    "audio/g2s1_py_17.mp3" => "../../../assets/audio/g2s1_py_17.mp3",
    "audio/g2s1_py_18.mp3" => "../../../assets/audio/g2s1_py_18.mp3",
    "audio/g2s1_py_07.mp3" => "../../../assets/audio/g2s1_py_07.mp3",
    "audio/g2s1_py_08.mp3" => "../../../assets/audio/g2s1_py_08.mp3",
    "audio/g2s1_py_09.mp3" => "../../../assets/audio/g2s1_py_09.mp3",
    "audio/g2s1_py_10.mp3" => "../../../assets/audio/g2s1_py_10.mp3",
    "audio/g2s1_py_11.mp3" => "../../../assets/audio/g2s1_py_11.mp3",
    "audio/g2s1_py_12.mp3" => "../../../assets/audio/g2s1_py_12.mp3",
    "audio/g2s1_py_15.mp3" => "../../../assets/audio/g2s1_py_15.mp3",
    "audio/g2s1_py_16.mp3" => "../../../assets/audio/g2s1_py_16.mp3",
    "audio/g2s1_py_19.mp3" => "../../../assets/audio/g2s1_py_19.mp3",
    "audio/g2s1_py_20.mp3" => "../../../assets/audio/g2s1_py_20.mp3",
    "audio/g2s1_zh_01.mp3" => "../../../assets/audio/g2s1_zh_01.mp3",
    "audio/g2s1_zh_02.mp3" => "../../../assets/audio/g2s1_zh_02.mp3",
    "audio/g2s1_zh_03.mp3" => "../../../assets/audio/g2s1_zh_03.mp3",
    "audio/g2s1_zh_04.mp3" => "../../../assets/audio/g2s1_zh_04.mp3",
    "audio/g2s1_zh_05.mp3" => "../../../assets/audio/g2s1_zh_05.mp3",
    "audio/g2s1_zh_06.mp3" => "../../../assets/audio/g2s1_zh_06.mp3",
    "audio/g2s1_zh_13.mp3" => "../../../assets/audio/g2s1_zh_13.mp3",
    "audio/g2s1_zh_15.mp3" => "../../../assets/audio/g2s1_zh_15.mp3",
    "audio/g2s1_zh_16.mp3" => "../../../assets/audio/g2s1_zh_16.mp3",
    "audio/g2s1_zh_17.mp3" => "../../../assets/audio/g2s1_zh_17.mp3",
    "audio/g2s1_zh_07.mp3" => "../../../assets/audio/g2s1_zh_07.mp3",
    "audio/g2s1_zh_08.mp3" => "../../../assets/audio/g2s1_zh_08.mp3",
    "audio/g2s1_zh_09.mp3" => "../../../assets/audio/g2s1_zh_09.mp3",
    "audio/g2s1_zh_10.mp3" => "../../../assets/audio/g2s1_zh_10.mp3",
    "audio/g2s1_zh_11.mp3" => "../../../assets/audio/g2s1_zh_11.mp3",
    "audio/g2s1_zh_12.mp3" => "../../../assets/audio/g2s1_zh_12.mp3",
    "audio/g2s1_zh_14.mp3" => "../../../assets/audio/g2s1_zh_14.mp3",
    "audio/g2s1_zh_18.mp3" => "../../../assets/audio/g2s1_zh_18.mp3",
    "audio/g2s1_zh_19.mp3" => "../../../assets/audio/g2s1_zh_19.mp3",
    "audio/g2s1_zh_20.mp3" => "../../../assets/audio/g2s1_zh_20.mp3",
    "audio/g2s1_en_01.mp3" => "../../../assets/audio/g2s1_en_01.mp3",
    "audio/g2s1_en_02.mp3" => "../../../assets/audio/g2s1_en_02.mp3",
    "audio/g2s1_en_03.mp3" => "../../../assets/audio/g2s1_en_03.mp3",
    "audio/g2s1_en_04.mp3" => "../../../assets/audio/g2s1_en_04.mp3",
    "audio/g2s1_en_05.mp3" => "../../../assets/audio/g2s1_en_05.mp3",
    "audio/g2s1_en_06.mp3" => "../../../assets/audio/g2s1_en_06.mp3",
    "audio/g2s1_en_13.mp3" => "../../../assets/audio/g2s1_en_13.mp3",
    "audio/g2s1_en_14.mp3" => "../../../assets/audio/g2s1_en_14.mp3",
    "audio/g2s1_en_17.mp3" => "../../../assets/audio/g2s1_en_17.mp3",
    "audio/g2s1_en_18.mp3" => "../../../assets/audio/g2s1_en_18.mp3",
    "audio/g2s1_en_07.mp3" => "../../../assets/audio/g2s1_en_07.mp3",
    "audio/g2s1_en_08.mp3" => "../../../assets/audio/g2s1_en_08.mp3",
    "audio/g2s1_en_09.mp3" => "../../../assets/audio/g2s1_en_09.mp3",
    "audio/g2s1_en_10.mp3" => "../../../assets/audio/g2s1_en_10.mp3",
    "audio/g2s1_en_11.mp3" => "../../../assets/audio/g2s1_en_11.mp3",
    "audio/g2s1_en_12.mp3" => "../../../assets/audio/g2s1_en_12.mp3",
    "audio/g2s1_en_15.mp3" => "../../../assets/audio/g2s1_en_15.mp3",
    "audio/g2s1_en_16.mp3" => "../../../assets/audio/g2s1_en_16.mp3",
    "audio/g2s1_en_19.mp3" => "../../../assets/audio/g2s1_en_19.mp3",
    "audio/g2s1_en_20.mp3" => "../../../assets/audio/g2s1_en_20.mp3",
    "audio/g2s1_ma_01.mp3" => "../../../assets/audio/g2s1_ma_01.mp3",
    "audio/g2s1_ma_02.mp3" => "../../../assets/audio/g2s1_ma_02.mp3",
    "audio/g2s1_ma_03.mp3" => "../../../assets/audio/g2s1_ma_03.mp3",
    "audio/g2s1_ma_04.mp3" => "../../../assets/audio/g2s1_ma_04.mp3",
    "audio/g2s1_ma_05.mp3" => "../../../assets/audio/g2s1_ma_05.mp3",
    "audio/g2s1_ma_06.mp3" => "../../../assets/audio/g2s1_ma_06.mp3",
    "audio/g2s1_ma_13.mp3" => "../../../assets/audio/g2s1_ma_13.mp3",
    "audio/g2s1_ma_15.mp3" => "../../../assets/audio/g2s1_ma_15.mp3",
    "audio/g2s1_ma_16.mp3" => "../../../assets/audio/g2s1_ma_16.mp3",
    "audio/g2s1_ma_17.mp3" => "../../../assets/audio/g2s1_ma_17.mp3",
    "audio/g2s1_ma_07.mp3" => "../../../assets/audio/g2s1_ma_07.mp3",
    "audio/g2s1_ma_08.mp3" => "../../../assets/audio/g2s1_ma_08.mp3",
    "audio/g2s1_ma_09.mp3" => "../../../assets/audio/g2s1_ma_09.mp3",
    "audio/g2s1_ma_10.mp3" => "../../../assets/audio/g2s1_ma_10.mp3",
    "audio/g2s1_ma_11.mp3" => "../../../assets/audio/g2s1_ma_11.mp3",
    "audio/g2s1_ma_12.mp3" => "../../../assets/audio/g2s1_ma_12.mp3",
    "audio/g2s1_ma_14.mp3" => "../../../assets/audio/g2s1_ma_14.mp3",
    "audio/g2s1_ma_18.mp3" => "../../../assets/audio/g2s1_ma_18.mp3",
    "audio/g2s1_ma_19.mp3" => "../../../assets/audio/g2s1_ma_19.mp3",
    "audio/g2s1_ma_20.mp3" => "../../../assets/audio/g2s1_ma_20.mp3",
    "audio/g2s2_py_01.mp3" => "../../../assets/audio/g2s2_py_01.mp3",
    "audio/g2s2_py_02.mp3" => "../../../assets/audio/g2s2_py_02.mp3",
    "audio/g2s2_py_03.mp3" => "../../../assets/audio/g2s2_py_03.mp3",
    "audio/g2s2_py_04.mp3" => "../../../assets/audio/g2s2_py_04.mp3",
    "audio/g2s2_py_05.mp3" => "../../../assets/audio/g2s2_py_05.mp3",
    "audio/g2s2_py_06.mp3" => "../../../assets/audio/g2s2_py_06.mp3",
    "audio/g2s2_py_13.mp3" => "../../../assets/audio/g2s2_py_13.mp3",
    "audio/g2s2_py_14.mp3" => "../../../assets/audio/g2s2_py_14.mp3",
    "audio/g2s2_py_17.mp3" => "../../../assets/audio/g2s2_py_17.mp3",
    "audio/g2s2_py_18.mp3" => "../../../assets/audio/g2s2_py_18.mp3",
    "audio/g2s2_py_07.mp3" => "../../../assets/audio/g2s2_py_07.mp3",
    "audio/g2s2_py_08.mp3" => "../../../assets/audio/g2s2_py_08.mp3",
    "audio/g2s2_py_09.mp3" => "../../../assets/audio/g2s2_py_09.mp3",
    "audio/g2s2_py_10.mp3" => "../../../assets/audio/g2s2_py_10.mp3",
    "audio/g2s2_py_11.mp3" => "../../../assets/audio/g2s2_py_11.mp3",
    "audio/g2s2_py_12.mp3" => "../../../assets/audio/g2s2_py_12.mp3",
    "audio/g2s2_py_15.mp3" => "../../../assets/audio/g2s2_py_15.mp3",
    "audio/g2s2_py_16.mp3" => "../../../assets/audio/g2s2_py_16.mp3",
    "audio/g2s2_py_19.mp3" => "../../../assets/audio/g2s2_py_19.mp3",
    "audio/g2s2_py_20.mp3" => "../../../assets/audio/g2s2_py_20.mp3",
    "audio/g2s2_zh_01.mp3" => "../../../assets/audio/g2s2_zh_01.mp3",
    "audio/g2s2_zh_02.mp3" => "../../../assets/audio/g2s2_zh_02.mp3",
    "audio/g2s2_zh_03.mp3" => "../../../assets/audio/g2s2_zh_03.mp3",
    "audio/g2s2_zh_04.mp3" => "../../../assets/audio/g2s2_zh_04.mp3",
    "audio/g2s2_zh_05.mp3" => "../../../assets/audio/g2s2_zh_05.mp3",
    "audio/g2s2_zh_06.mp3" => "../../../assets/audio/g2s2_zh_06.mp3",
    "audio/g2s2_zh_13.mp3" => "../../../assets/audio/g2s2_zh_13.mp3",
    "audio/g2s2_zh_15.mp3" => "../../../assets/audio/g2s2_zh_15.mp3",
    "audio/g2s2_zh_16.mp3" => "../../../assets/audio/g2s2_zh_16.mp3",
    "audio/g2s2_zh_17.mp3" => "../../../assets/audio/g2s2_zh_17.mp3",
    "audio/g2s2_zh_07.mp3" => "../../../assets/audio/g2s2_zh_07.mp3",
    "audio/g2s2_zh_08.mp3" => "../../../assets/audio/g2s2_zh_08.mp3",
    "audio/g2s2_zh_09.mp3" => "../../../assets/audio/g2s2_zh_09.mp3",
    "audio/g2s2_zh_10.mp3" => "../../../assets/audio/g2s2_zh_10.mp3",
    "audio/g2s2_zh_11.mp3" => "../../../assets/audio/g2s2_zh_11.mp3",
    "audio/g2s2_zh_12.mp3" => "../../../assets/audio/g2s2_zh_12.mp3",
    "audio/g2s2_zh_14.mp3" => "../../../assets/audio/g2s2_zh_14.mp3",
    "audio/g2s2_zh_18.mp3" => "../../../assets/audio/g2s2_zh_18.mp3",
    "audio/g2s2_zh_19.mp3" => "../../../assets/audio/g2s2_zh_19.mp3",
    "audio/g2s2_zh_20.mp3" => "../../../assets/audio/g2s2_zh_20.mp3",
    "audio/g2s2_en_01.mp3" => "../../../assets/audio/g2s2_en_01.mp3",
    "audio/g2s2_en_02.mp3" => "../../../assets/audio/g2s2_en_02.mp3",
    "audio/g2s2_en_03.mp3" => "../../../assets/audio/g2s2_en_03.mp3",
    "audio/g2s2_en_04.mp3" => "../../../assets/audio/g2s2_en_04.mp3",
    "audio/g2s2_en_05.mp3" => "../../../assets/audio/g2s2_en_05.mp3",
    "audio/g2s2_en_06.mp3" => "../../../assets/audio/g2s2_en_06.mp3",
    "audio/g2s2_en_13.mp3" => "../../../assets/audio/g2s2_en_13.mp3",
    "audio/g2s2_en_14.mp3" => "../../../assets/audio/g2s2_en_14.mp3",
    "audio/g2s2_en_17.mp3" => "../../../assets/audio/g2s2_en_17.mp3",
    "audio/g2s2_en_18.mp3" => "../../../assets/audio/g2s2_en_18.mp3",
    "audio/g2s2_en_07.mp3" => "../../../assets/audio/g2s2_en_07.mp3",
    "audio/g2s2_en_08.mp3" => "../../../assets/audio/g2s2_en_08.mp3",
    "audio/g2s2_en_09.mp3" => "../../../assets/audio/g2s2_en_09.mp3",
    "audio/g2s2_en_10.mp3" => "../../../assets/audio/g2s2_en_10.mp3",
    "audio/g2s2_en_11.mp3" => "../../../assets/audio/g2s2_en_11.mp3",
    "audio/g2s2_en_12.mp3" => "../../../assets/audio/g2s2_en_12.mp3",
    "audio/g2s2_en_15.mp3" => "../../../assets/audio/g2s2_en_15.mp3",
    "audio/g2s2_en_16.mp3" => "../../../assets/audio/g2s2_en_16.mp3",
    "audio/g2s2_en_19.mp3" => "../../../assets/audio/g2s2_en_19.mp3",
    "audio/g2s2_en_20.mp3" => "../../../assets/audio/g2s2_en_20.mp3",
    "audio/g2s2_ma_01.mp3" => "../../../assets/audio/g2s2_ma_01.mp3",
    "audio/g2s2_ma_02.mp3" => "../../../assets/audio/g2s2_ma_02.mp3",
    "audio/g2s2_ma_03.mp3" => "../../../assets/audio/g2s2_ma_03.mp3",
    "audio/g2s2_ma_04.mp3" => "../../../assets/audio/g2s2_ma_04.mp3",
    "audio/g2s2_ma_05.mp3" => "../../../assets/audio/g2s2_ma_05.mp3",
    "audio/g2s2_ma_06.mp3" => "../../../assets/audio/g2s2_ma_06.mp3",
    "audio/g2s2_ma_13.mp3" => "../../../assets/audio/g2s2_ma_13.mp3",
    "audio/g2s2_ma_15.mp3" => "../../../assets/audio/g2s2_ma_15.mp3",
    "audio/g2s2_ma_16.mp3" => "../../../assets/audio/g2s2_ma_16.mp3",
    "audio/g2s2_ma_17.mp3" => "../../../assets/audio/g2s2_ma_17.mp3",
    "audio/g2s2_ma_07.mp3" => "../../../assets/audio/g2s2_ma_07.mp3",
    "audio/g2s2_ma_08.mp3" => "../../../assets/audio/g2s2_ma_08.mp3",
    "audio/g2s2_ma_09.mp3" => "../../../assets/audio/g2s2_ma_09.mp3",
    "audio/g2s2_ma_10.mp3" => "../../../assets/audio/g2s2_ma_10.mp3",
    "audio/g2s2_ma_11.mp3" => "../../../assets/audio/g2s2_ma_11.mp3",
    "audio/g2s2_ma_12.mp3" => "../../../assets/audio/g2s2_ma_12.mp3",
    "audio/g2s2_ma_14.mp3" => "../../../assets/audio/g2s2_ma_14.mp3",
    "audio/g2s2_ma_18.mp3" => "../../../assets/audio/g2s2_ma_18.mp3",
    "audio/g2s2_ma_19.mp3" => "../../../assets/audio/g2s2_ma_19.mp3",
    "audio/g2s2_ma_20.mp3" => "../../../assets/audio/g2s2_ma_20.mp3",
    "audio/prompt/en_01.mp3" => "../../../assets/audio/prompt/en_01.mp3",
    "audio/prompt/en_02.mp3" => "../../../assets/audio/prompt/en_02.mp3",
    "audio/prompt/en_03.mp3" => "../../../assets/audio/prompt/en_03.mp3",
    "audio/prompt/en_04.mp3" => "../../../assets/audio/prompt/en_04.mp3",
    "audio/prompt/en_05.mp3" => "../../../assets/audio/prompt/en_05.mp3",
    "audio/prompt/en_06.mp3" => "../../../assets/audio/prompt/en_06.mp3",
    "audio/prompt/en_07.mp3" => "../../../assets/audio/prompt/en_07.mp3",
    "audio/prompt/en_08.mp3" => "../../../assets/audio/prompt/en_08.mp3",
    "audio/prompt/en_09.mp3" => "../../../assets/audio/prompt/en_09.mp3",
    "audio/prompt/en_10.mp3" => "../../../assets/audio/prompt/en_10.mp3",
    "audio/prompt/en_11.mp3" => "../../../assets/audio/prompt/en_11.mp3",
    "audio/prompt/en_12.mp3" => "../../../assets/audio/prompt/en_12.mp3",
    "audio/prompt/en_14.mp3" => "../../../assets/audio/prompt/en_14.mp3",
    "audio/prompt/en_16.mp3" => "../../../assets/audio/prompt/en_16.mp3",
    "audio/prompt/g1s2_en_01.mp3" => "../../../assets/audio/prompt/g1s2_en_01.mp3",
    "audio/prompt/g1s2_en_02.mp3" => "../../../assets/audio/prompt/g1s2_en_02.mp3",
    "audio/prompt/g1s2_en_03.mp3" => "../../../assets/audio/prompt/g1s2_en_03.mp3",
    "audio/prompt/g1s2_en_04.mp3" => "../../../assets/audio/prompt/g1s2_en_04.mp3",
    "audio/prompt/g1s2_en_05.mp3" => "../../../assets/audio/prompt/g1s2_en_05.mp3",
    "audio/prompt/g1s2_en_06.mp3" => "../../../assets/audio/prompt/g1s2_en_06.mp3",
    "audio/prompt/g1s2_en_07.mp3" => "../../../assets/audio/prompt/g1s2_en_07.mp3",
    "audio/prompt/g1s2_en_08.mp3" => "../../../assets/audio/prompt/g1s2_en_08.mp3",
    "audio/prompt/g1s2_en_09.mp3" => "../../../assets/audio/prompt/g1s2_en_09.mp3",
    "audio/prompt/g1s2_en_10.mp3" => "../../../assets/audio/prompt/g1s2_en_10.mp3",
    "audio/prompt/g1s2_en_11.mp3" => "../../../assets/audio/prompt/g1s2_en_11.mp3",
    "audio/prompt/g1s2_en_12.mp3" => "../../../assets/audio/prompt/g1s2_en_12.mp3",
    "audio/prompt/g1s2_en_14.mp3" => "../../../assets/audio/prompt/g1s2_en_14.mp3",
    "audio/prompt/g1s2_en_16.mp3" => "../../../assets/audio/prompt/g1s2_en_16.mp3",
    "audio/prompt/g1s2_en_17.mp3" => "../../../assets/audio/prompt/g1s2_en_17.mp3",
    "audio/prompt/g1s2_en_18.mp3" => "../../../assets/audio/prompt/g1s2_en_18.mp3",
    "audio/prompt/g1s2_en_19.mp3" => "../../../assets/audio/prompt/g1s2_en_19.mp3",
    "audio/prompt/g1s2_en_20.mp3" => "../../../assets/audio/prompt/g1s2_en_20.mp3",
    "audio/prompt/g1s2_ma_01.mp3" => "../../../assets/audio/prompt/g1s2_ma_01.mp3",
    "audio/prompt/g1s2_ma_02.mp3" => "../../../assets/audio/prompt/g1s2_ma_02.mp3",
    "audio/prompt/g1s2_ma_03.mp3" => "../../../assets/audio/prompt/g1s2_ma_03.mp3",
    "audio/prompt/g1s2_ma_04.mp3" => "../../../assets/audio/prompt/g1s2_ma_04.mp3",
    "audio/prompt/g1s2_ma_05.mp3" => "../../../assets/audio/prompt/g1s2_ma_05.mp3",
    "audio/prompt/g1s2_ma_06.mp3" => "../../../assets/audio/prompt/g1s2_ma_06.mp3",
    "audio/prompt/g1s2_ma_07.mp3" => "../../../assets/audio/prompt/g1s2_ma_07.mp3",
    "audio/prompt/g1s2_ma_08.mp3" => "../../../assets/audio/prompt/g1s2_ma_08.mp3",
    "audio/prompt/g1s2_ma_09.mp3" => "../../../assets/audio/prompt/g1s2_ma_09.mp3",
    "audio/prompt/g1s2_ma_10.mp3" => "../../../assets/audio/prompt/g1s2_ma_10.mp3",
    "audio/prompt/g1s2_ma_11.mp3" => "../../../assets/audio/prompt/g1s2_ma_11.mp3",
    "audio/prompt/g1s2_ma_12.mp3" => "../../../assets/audio/prompt/g1s2_ma_12.mp3",
    "audio/prompt/g1s2_ma_15.mp3" => "../../../assets/audio/prompt/g1s2_ma_15.mp3",
    "audio/prompt/g1s2_ma_16.mp3" => "../../../assets/audio/prompt/g1s2_ma_16.mp3",
    "audio/prompt/g1s2_ma_17.mp3" => "../../../assets/audio/prompt/g1s2_ma_17.mp3",
    "audio/prompt/g1s2_ma_18.mp3" => "../../../assets/audio/prompt/g1s2_ma_18.mp3",
    "audio/prompt/g1s2_ma_19.mp3" => "../../../assets/audio/prompt/g1s2_ma_19.mp3",
    "audio/prompt/g1s2_ma_20.mp3" => "../../../assets/audio/prompt/g1s2_ma_20.mp3",
    "audio/prompt/g1s2_py_01.mp3" => "../../../assets/audio/prompt/g1s2_py_01.mp3",
    "audio/prompt/g1s2_py_02.mp3" => "../../../assets/audio/prompt/g1s2_py_02.mp3",
    "audio/prompt/g1s2_py_03.mp3" => "../../../assets/audio/prompt/g1s2_py_03.mp3",
    "audio/prompt/g1s2_py_04.mp3" => "../../../assets/audio/prompt/g1s2_py_04.mp3",
    "audio/prompt/g1s2_py_05.mp3" => "../../../assets/audio/prompt/g1s2_py_05.mp3",
    "audio/prompt/g1s2_py_06.mp3" => "../../../assets/audio/prompt/g1s2_py_06.mp3",
    "audio/prompt/g1s2_py_07.mp3" => "../../../assets/audio/prompt/g1s2_py_07.mp3",
    "audio/prompt/g1s2_py_08.mp3" => "../../../assets/audio/prompt/g1s2_py_08.mp3",
    "audio/prompt/g1s2_py_09.mp3" => "../../../assets/audio/prompt/g1s2_py_09.mp3",
    "audio/prompt/g1s2_py_10.mp3" => "../../../assets/audio/prompt/g1s2_py_10.mp3",
    "audio/prompt/g1s2_py_11.mp3" => "../../../assets/audio/prompt/g1s2_py_11.mp3",
    "audio/prompt/g1s2_py_12.mp3" => "../../../assets/audio/prompt/g1s2_py_12.mp3",
    "audio/prompt/g1s2_py_14.mp3" => "../../../assets/audio/prompt/g1s2_py_14.mp3",
    "audio/prompt/g1s2_py_16.mp3" => "../../../assets/audio/prompt/g1s2_py_16.mp3",
    "audio/prompt/g1s2_py_17.mp3" => "../../../assets/audio/prompt/g1s2_py_17.mp3",
    "audio/prompt/g1s2_py_18.mp3" => "../../../assets/audio/prompt/g1s2_py_18.mp3",
    "audio/prompt/g1s2_py_19.mp3" => "../../../assets/audio/prompt/g1s2_py_19.mp3",
    "audio/prompt/g1s2_py_20.mp3" => "../../../assets/audio/prompt/g1s2_py_20.mp3",
    "audio/prompt/g1s2_zh_01.mp3" => "../../../assets/audio/prompt/g1s2_zh_01.mp3",
    "audio/prompt/g1s2_zh_02.mp3" => "../../../assets/audio/prompt/g1s2_zh_02.mp3",
    "audio/prompt/g1s2_zh_03.mp3" => "../../../assets/audio/prompt/g1s2_zh_03.mp3",
    "audio/prompt/g1s2_zh_04.mp3" => "../../../assets/audio/prompt/g1s2_zh_04.mp3",
    "audio/prompt/g1s2_zh_05.mp3" => "../../../assets/audio/prompt/g1s2_zh_05.mp3",
    "audio/prompt/g1s2_zh_06.mp3" => "../../../assets/audio/prompt/g1s2_zh_06.mp3",
    "audio/prompt/g1s2_zh_07.mp3" => "../../../assets/audio/prompt/g1s2_zh_07.mp3",
    "audio/prompt/g1s2_zh_08.mp3" => "../../../assets/audio/prompt/g1s2_zh_08.mp3",
    "audio/prompt/g1s2_zh_09.mp3" => "../../../assets/audio/prompt/g1s2_zh_09.mp3",
    "audio/prompt/g1s2_zh_10.mp3" => "../../../assets/audio/prompt/g1s2_zh_10.mp3",
    "audio/prompt/g1s2_zh_11.mp3" => "../../../assets/audio/prompt/g1s2_zh_11.mp3",
    "audio/prompt/g1s2_zh_12.mp3" => "../../../assets/audio/prompt/g1s2_zh_12.mp3",
    "audio/prompt/g1s2_zh_15.mp3" => "../../../assets/audio/prompt/g1s2_zh_15.mp3",
    "audio/prompt/g1s2_zh_16.mp3" => "../../../assets/audio/prompt/g1s2_zh_16.mp3",
    "audio/prompt/g1s2_zh_17.mp3" => "../../../assets/audio/prompt/g1s2_zh_17.mp3",
    "audio/prompt/g1s2_zh_18.mp3" => "../../../assets/audio/prompt/g1s2_zh_18.mp3",
    "audio/prompt/g1s2_zh_19.mp3" => "../../../assets/audio/prompt/g1s2_zh_19.mp3",
    "audio/prompt/g1s2_zh_20.mp3" => "../../../assets/audio/prompt/g1s2_zh_20.mp3",
    "audio/prompt/g2s1_en_01.mp3" => "../../../assets/audio/prompt/g2s1_en_01.mp3",
    "audio/prompt/g2s1_en_02.mp3" => "../../../assets/audio/prompt/g2s1_en_02.mp3",
    "audio/prompt/g2s1_en_03.mp3" => "../../../assets/audio/prompt/g2s1_en_03.mp3",
    "audio/prompt/g2s1_en_04.mp3" => "../../../assets/audio/prompt/g2s1_en_04.mp3",
    "audio/prompt/g2s1_en_05.mp3" => "../../../assets/audio/prompt/g2s1_en_05.mp3",
    "audio/prompt/g2s1_en_06.mp3" => "../../../assets/audio/prompt/g2s1_en_06.mp3",
    "audio/prompt/g2s1_en_07.mp3" => "../../../assets/audio/prompt/g2s1_en_07.mp3",
    "audio/prompt/g2s1_en_08.mp3" => "../../../assets/audio/prompt/g2s1_en_08.mp3",
    "audio/prompt/g2s1_en_09.mp3" => "../../../assets/audio/prompt/g2s1_en_09.mp3",
    "audio/prompt/g2s1_en_10.mp3" => "../../../assets/audio/prompt/g2s1_en_10.mp3",
    "audio/prompt/g2s1_en_11.mp3" => "../../../assets/audio/prompt/g2s1_en_11.mp3",
    "audio/prompt/g2s1_en_12.mp3" => "../../../assets/audio/prompt/g2s1_en_12.mp3",
    "audio/prompt/g2s1_en_14.mp3" => "../../../assets/audio/prompt/g2s1_en_14.mp3",
    "audio/prompt/g2s1_en_16.mp3" => "../../../assets/audio/prompt/g2s1_en_16.mp3",
    "audio/prompt/g2s1_en_17.mp3" => "../../../assets/audio/prompt/g2s1_en_17.mp3",
    "audio/prompt/g2s1_en_18.mp3" => "../../../assets/audio/prompt/g2s1_en_18.mp3",
    "audio/prompt/g2s1_en_19.mp3" => "../../../assets/audio/prompt/g2s1_en_19.mp3",
    "audio/prompt/g2s1_en_20.mp3" => "../../../assets/audio/prompt/g2s1_en_20.mp3",
    "audio/prompt/g2s1_ma_01.mp3" => "../../../assets/audio/prompt/g2s1_ma_01.mp3",
    "audio/prompt/g2s1_ma_02.mp3" => "../../../assets/audio/prompt/g2s1_ma_02.mp3",
    "audio/prompt/g2s1_ma_03.mp3" => "../../../assets/audio/prompt/g2s1_ma_03.mp3",
    "audio/prompt/g2s1_ma_04.mp3" => "../../../assets/audio/prompt/g2s1_ma_04.mp3",
    "audio/prompt/g2s1_ma_05.mp3" => "../../../assets/audio/prompt/g2s1_ma_05.mp3",
    "audio/prompt/g2s1_ma_06.mp3" => "../../../assets/audio/prompt/g2s1_ma_06.mp3",
    "audio/prompt/g2s1_ma_07.mp3" => "../../../assets/audio/prompt/g2s1_ma_07.mp3",
    "audio/prompt/g2s1_ma_08.mp3" => "../../../assets/audio/prompt/g2s1_ma_08.mp3",
    "audio/prompt/g2s1_ma_09.mp3" => "../../../assets/audio/prompt/g2s1_ma_09.mp3",
    "audio/prompt/g2s1_ma_10.mp3" => "../../../assets/audio/prompt/g2s1_ma_10.mp3",
    "audio/prompt/g2s1_ma_11.mp3" => "../../../assets/audio/prompt/g2s1_ma_11.mp3",
    "audio/prompt/g2s1_ma_12.mp3" => "../../../assets/audio/prompt/g2s1_ma_12.mp3",
    "audio/prompt/g2s1_ma_15.mp3" => "../../../assets/audio/prompt/g2s1_ma_15.mp3",
    "audio/prompt/g2s1_ma_16.mp3" => "../../../assets/audio/prompt/g2s1_ma_16.mp3",
    "audio/prompt/g2s1_ma_17.mp3" => "../../../assets/audio/prompt/g2s1_ma_17.mp3",
    "audio/prompt/g2s1_ma_18.mp3" => "../../../assets/audio/prompt/g2s1_ma_18.mp3",
    "audio/prompt/g2s1_ma_19.mp3" => "../../../assets/audio/prompt/g2s1_ma_19.mp3",
    "audio/prompt/g2s1_ma_20.mp3" => "../../../assets/audio/prompt/g2s1_ma_20.mp3",
    "audio/prompt/g2s1_py_01.mp3" => "../../../assets/audio/prompt/g2s1_py_01.mp3",
    "audio/prompt/g2s1_py_02.mp3" => "../../../assets/audio/prompt/g2s1_py_02.mp3",
    "audio/prompt/g2s1_py_03.mp3" => "../../../assets/audio/prompt/g2s1_py_03.mp3",
    "audio/prompt/g2s1_py_04.mp3" => "../../../assets/audio/prompt/g2s1_py_04.mp3",
    "audio/prompt/g2s1_py_05.mp3" => "../../../assets/audio/prompt/g2s1_py_05.mp3",
    "audio/prompt/g2s1_py_06.mp3" => "../../../assets/audio/prompt/g2s1_py_06.mp3",
    "audio/prompt/g2s1_py_07.mp3" => "../../../assets/audio/prompt/g2s1_py_07.mp3",
    "audio/prompt/g2s1_py_08.mp3" => "../../../assets/audio/prompt/g2s1_py_08.mp3",
    "audio/prompt/g2s1_py_09.mp3" => "../../../assets/audio/prompt/g2s1_py_09.mp3",
    "audio/prompt/g2s1_py_10.mp3" => "../../../assets/audio/prompt/g2s1_py_10.mp3",
    "audio/prompt/g2s1_py_11.mp3" => "../../../assets/audio/prompt/g2s1_py_11.mp3",
    "audio/prompt/g2s1_py_12.mp3" => "../../../assets/audio/prompt/g2s1_py_12.mp3",
    "audio/prompt/g2s1_py_14.mp3" => "../../../assets/audio/prompt/g2s1_py_14.mp3",
    "audio/prompt/g2s1_py_16.mp3" => "../../../assets/audio/prompt/g2s1_py_16.mp3",
    "audio/prompt/g2s1_py_17.mp3" => "../../../assets/audio/prompt/g2s1_py_17.mp3",
    "audio/prompt/g2s1_py_18.mp3" => "../../../assets/audio/prompt/g2s1_py_18.mp3",
    "audio/prompt/g2s1_py_19.mp3" => "../../../assets/audio/prompt/g2s1_py_19.mp3",
    "audio/prompt/g2s1_py_20.mp3" => "../../../assets/audio/prompt/g2s1_py_20.mp3",
    "audio/prompt/g2s1_zh_01.mp3" => "../../../assets/audio/prompt/g2s1_zh_01.mp3",
    "audio/prompt/g2s1_zh_02.mp3" => "../../../assets/audio/prompt/g2s1_zh_02.mp3",
    "audio/prompt/g2s1_zh_03.mp3" => "../../../assets/audio/prompt/g2s1_zh_03.mp3",
    "audio/prompt/g2s1_zh_04.mp3" => "../../../assets/audio/prompt/g2s1_zh_04.mp3",
    "audio/prompt/g2s1_zh_05.mp3" => "../../../assets/audio/prompt/g2s1_zh_05.mp3",
    "audio/prompt/g2s1_zh_06.mp3" => "../../../assets/audio/prompt/g2s1_zh_06.mp3",
    "audio/prompt/g2s1_zh_07.mp3" => "../../../assets/audio/prompt/g2s1_zh_07.mp3",
    "audio/prompt/g2s1_zh_08.mp3" => "../../../assets/audio/prompt/g2s1_zh_08.mp3",
    "audio/prompt/g2s1_zh_09.mp3" => "../../../assets/audio/prompt/g2s1_zh_09.mp3",
    "audio/prompt/g2s1_zh_10.mp3" => "../../../assets/audio/prompt/g2s1_zh_10.mp3",
    "audio/prompt/g2s1_zh_11.mp3" => "../../../assets/audio/prompt/g2s1_zh_11.mp3",
    "audio/prompt/g2s1_zh_12.mp3" => "../../../assets/audio/prompt/g2s1_zh_12.mp3",
    "audio/prompt/g2s1_zh_15.mp3" => "../../../assets/audio/prompt/g2s1_zh_15.mp3",
    "audio/prompt/g2s1_zh_16.mp3" => "../../../assets/audio/prompt/g2s1_zh_16.mp3",
    "audio/prompt/g2s1_zh_17.mp3" => "../../../assets/audio/prompt/g2s1_zh_17.mp3",
    "audio/prompt/g2s1_zh_18.mp3" => "../../../assets/audio/prompt/g2s1_zh_18.mp3",
    "audio/prompt/g2s1_zh_19.mp3" => "../../../assets/audio/prompt/g2s1_zh_19.mp3",
    "audio/prompt/g2s1_zh_20.mp3" => "../../../assets/audio/prompt/g2s1_zh_20.mp3",
    "audio/prompt/g2s2_en_01.mp3" => "../../../assets/audio/prompt/g2s2_en_01.mp3",
    "audio/prompt/g2s2_en_02.mp3" => "../../../assets/audio/prompt/g2s2_en_02.mp3",
    "audio/prompt/g2s2_en_03.mp3" => "../../../assets/audio/prompt/g2s2_en_03.mp3",
    "audio/prompt/g2s2_en_04.mp3" => "../../../assets/audio/prompt/g2s2_en_04.mp3",
    "audio/prompt/g2s2_en_05.mp3" => "../../../assets/audio/prompt/g2s2_en_05.mp3",
    "audio/prompt/g2s2_en_06.mp3" => "../../../assets/audio/prompt/g2s2_en_06.mp3",
    "audio/prompt/g2s2_en_07.mp3" => "../../../assets/audio/prompt/g2s2_en_07.mp3",
    "audio/prompt/g2s2_en_08.mp3" => "../../../assets/audio/prompt/g2s2_en_08.mp3",
    "audio/prompt/g2s2_en_09.mp3" => "../../../assets/audio/prompt/g2s2_en_09.mp3",
    "audio/prompt/g2s2_en_10.mp3" => "../../../assets/audio/prompt/g2s2_en_10.mp3",
    "audio/prompt/g2s2_en_11.mp3" => "../../../assets/audio/prompt/g2s2_en_11.mp3",
    "audio/prompt/g2s2_en_12.mp3" => "../../../assets/audio/prompt/g2s2_en_12.mp3",
    "audio/prompt/g2s2_en_14.mp3" => "../../../assets/audio/prompt/g2s2_en_14.mp3",
    "audio/prompt/g2s2_en_16.mp3" => "../../../assets/audio/prompt/g2s2_en_16.mp3",
    "audio/prompt/g2s2_en_17.mp3" => "../../../assets/audio/prompt/g2s2_en_17.mp3",
    "audio/prompt/g2s2_en_18.mp3" => "../../../assets/audio/prompt/g2s2_en_18.mp3",
    "audio/prompt/g2s2_en_19.mp3" => "../../../assets/audio/prompt/g2s2_en_19.mp3",
    "audio/prompt/g2s2_en_20.mp3" => "../../../assets/audio/prompt/g2s2_en_20.mp3",
    "audio/prompt/g2s2_ma_01.mp3" => "../../../assets/audio/prompt/g2s2_ma_01.mp3",
    "audio/prompt/g2s2_ma_02.mp3" => "../../../assets/audio/prompt/g2s2_ma_02.mp3",
    "audio/prompt/g2s2_ma_03.mp3" => "../../../assets/audio/prompt/g2s2_ma_03.mp3",
    "audio/prompt/g2s2_ma_04.mp3" => "../../../assets/audio/prompt/g2s2_ma_04.mp3",
    "audio/prompt/g2s2_ma_05.mp3" => "../../../assets/audio/prompt/g2s2_ma_05.mp3",
    "audio/prompt/g2s2_ma_06.mp3" => "../../../assets/audio/prompt/g2s2_ma_06.mp3",
    "audio/prompt/g2s2_ma_07.mp3" => "../../../assets/audio/prompt/g2s2_ma_07.mp3",
    "audio/prompt/g2s2_ma_08.mp3" => "../../../assets/audio/prompt/g2s2_ma_08.mp3",
    "audio/prompt/g2s2_ma_09.mp3" => "../../../assets/audio/prompt/g2s2_ma_09.mp3",
    "audio/prompt/g2s2_ma_10.mp3" => "../../../assets/audio/prompt/g2s2_ma_10.mp3",
    "audio/prompt/g2s2_ma_11.mp3" => "../../../assets/audio/prompt/g2s2_ma_11.mp3",
    "audio/prompt/g2s2_ma_12.mp3" => "../../../assets/audio/prompt/g2s2_ma_12.mp3",
    "audio/prompt/g2s2_ma_15.mp3" => "../../../assets/audio/prompt/g2s2_ma_15.mp3",
    "audio/prompt/g2s2_ma_16.mp3" => "../../../assets/audio/prompt/g2s2_ma_16.mp3",
    "audio/prompt/g2s2_ma_17.mp3" => "../../../assets/audio/prompt/g2s2_ma_17.mp3",
    "audio/prompt/g2s2_ma_18.mp3" => "../../../assets/audio/prompt/g2s2_ma_18.mp3",
    "audio/prompt/g2s2_ma_19.mp3" => "../../../assets/audio/prompt/g2s2_ma_19.mp3",
    "audio/prompt/g2s2_ma_20.mp3" => "../../../assets/audio/prompt/g2s2_ma_20.mp3",
    "audio/prompt/g2s2_py_01.mp3" => "../../../assets/audio/prompt/g2s2_py_01.mp3",
    "audio/prompt/g2s2_py_02.mp3" => "../../../assets/audio/prompt/g2s2_py_02.mp3",
    "audio/prompt/g2s2_py_03.mp3" => "../../../assets/audio/prompt/g2s2_py_03.mp3",
    "audio/prompt/g2s2_py_04.mp3" => "../../../assets/audio/prompt/g2s2_py_04.mp3",
    "audio/prompt/g2s2_py_05.mp3" => "../../../assets/audio/prompt/g2s2_py_05.mp3",
    "audio/prompt/g2s2_py_06.mp3" => "../../../assets/audio/prompt/g2s2_py_06.mp3",
    "audio/prompt/g2s2_py_07.mp3" => "../../../assets/audio/prompt/g2s2_py_07.mp3",
    "audio/prompt/g2s2_py_08.mp3" => "../../../assets/audio/prompt/g2s2_py_08.mp3",
    "audio/prompt/g2s2_py_09.mp3" => "../../../assets/audio/prompt/g2s2_py_09.mp3",
    "audio/prompt/g2s2_py_10.mp3" => "../../../assets/audio/prompt/g2s2_py_10.mp3",
    "audio/prompt/g2s2_py_11.mp3" => "../../../assets/audio/prompt/g2s2_py_11.mp3",
    "audio/prompt/g2s2_py_12.mp3" => "../../../assets/audio/prompt/g2s2_py_12.mp3",
    "audio/prompt/g2s2_py_14.mp3" => "../../../assets/audio/prompt/g2s2_py_14.mp3",
    "audio/prompt/g2s2_py_16.mp3" => "../../../assets/audio/prompt/g2s2_py_16.mp3",
    "audio/prompt/g2s2_py_17.mp3" => "../../../assets/audio/prompt/g2s2_py_17.mp3",
    "audio/prompt/g2s2_py_18.mp3" => "../../../assets/audio/prompt/g2s2_py_18.mp3",
    "audio/prompt/g2s2_py_19.mp3" => "../../../assets/audio/prompt/g2s2_py_19.mp3",
    "audio/prompt/g2s2_py_20.mp3" => "../../../assets/audio/prompt/g2s2_py_20.mp3",
    "audio/prompt/g2s2_zh_01.mp3" => "../../../assets/audio/prompt/g2s2_zh_01.mp3",
    "audio/prompt/g2s2_zh_02.mp3" => "../../../assets/audio/prompt/g2s2_zh_02.mp3",
    "audio/prompt/g2s2_zh_03.mp3" => "../../../assets/audio/prompt/g2s2_zh_03.mp3",
    "audio/prompt/g2s2_zh_04.mp3" => "../../../assets/audio/prompt/g2s2_zh_04.mp3",
    "audio/prompt/g2s2_zh_05.mp3" => "../../../assets/audio/prompt/g2s2_zh_05.mp3",
    "audio/prompt/g2s2_zh_06.mp3" => "../../../assets/audio/prompt/g2s2_zh_06.mp3",
    "audio/prompt/g2s2_zh_07.mp3" => "../../../assets/audio/prompt/g2s2_zh_07.mp3",
    "audio/prompt/g2s2_zh_08.mp3" => "../../../assets/audio/prompt/g2s2_zh_08.mp3",
    "audio/prompt/g2s2_zh_09.mp3" => "../../../assets/audio/prompt/g2s2_zh_09.mp3",
    "audio/prompt/g2s2_zh_10.mp3" => "../../../assets/audio/prompt/g2s2_zh_10.mp3",
    "audio/prompt/g2s2_zh_11.mp3" => "../../../assets/audio/prompt/g2s2_zh_11.mp3",
    "audio/prompt/g2s2_zh_12.mp3" => "../../../assets/audio/prompt/g2s2_zh_12.mp3",
    "audio/prompt/g2s2_zh_15.mp3" => "../../../assets/audio/prompt/g2s2_zh_15.mp3",
    "audio/prompt/g2s2_zh_16.mp3" => "../../../assets/audio/prompt/g2s2_zh_16.mp3",
    "audio/prompt/g2s2_zh_17.mp3" => "../../../assets/audio/prompt/g2s2_zh_17.mp3",
    "audio/prompt/g2s2_zh_18.mp3" => "../../../assets/audio/prompt/g2s2_zh_18.mp3",
    "audio/prompt/g2s2_zh_19.mp3" => "../../../assets/audio/prompt/g2s2_zh_19.mp3",
    "audio/prompt/g2s2_zh_20.mp3" => "../../../assets/audio/prompt/g2s2_zh_20.mp3",
    "audio/prompt/ma_01.mp3" => "../../../assets/audio/prompt/ma_01.mp3",
    "audio/prompt/ma_02.mp3" => "../../../assets/audio/prompt/ma_02.mp3",
    "audio/prompt/ma_03.mp3" => "../../../assets/audio/prompt/ma_03.mp3",
    "audio/prompt/ma_04.mp3" => "../../../assets/audio/prompt/ma_04.mp3",
    "audio/prompt/ma_05.mp3" => "../../../assets/audio/prompt/ma_05.mp3",
    "audio/prompt/ma_06.mp3" => "../../../assets/audio/prompt/ma_06.mp3",
    "audio/prompt/ma_07.mp3" => "../../../assets/audio/prompt/ma_07.mp3",
    "audio/prompt/ma_08.mp3" => "../../../assets/audio/prompt/ma_08.mp3",
    "audio/prompt/ma_09.mp3" => "../../../assets/audio/prompt/ma_09.mp3",
    "audio/prompt/ma_10.mp3" => "../../../assets/audio/prompt/ma_10.mp3",
    "audio/prompt/ma_11.mp3" => "../../../assets/audio/prompt/ma_11.mp3",
    "audio/prompt/ma_12.mp3" => "../../../assets/audio/prompt/ma_12.mp3",
    "audio/prompt/py_02.mp3" => "../../../assets/audio/prompt/py_02.mp3",
    "audio/prompt/py_03.mp3" => "../../../assets/audio/prompt/py_03.mp3",
    "audio/prompt/py_04.mp3" => "../../../assets/audio/prompt/py_04.mp3",
    "audio/prompt/py_05.mp3" => "../../../assets/audio/prompt/py_05.mp3",
    "audio/prompt/py_06.mp3" => "../../../assets/audio/prompt/py_06.mp3",
    "audio/prompt/py_07.mp3" => "../../../assets/audio/prompt/py_07.mp3",
    "audio/prompt/py_08.mp3" => "../../../assets/audio/prompt/py_08.mp3",
    "audio/prompt/py_09.mp3" => "../../../assets/audio/prompt/py_09.mp3",
    "audio/prompt/py_10.mp3" => "../../../assets/audio/prompt/py_10.mp3",
    "audio/prompt/py_11.mp3" => "../../../assets/audio/prompt/py_11.mp3",
    "audio/prompt/py_12.mp3" => "../../../assets/audio/prompt/py_12.mp3",
    "audio/prompt/py_14.mp3" => "../../../assets/audio/prompt/py_14.mp3",
    "audio/prompt/py_16.mp3" => "../../../assets/audio/prompt/py_16.mp3",
    "audio/prompt/zh_01.mp3" => "../../../assets/audio/prompt/zh_01.mp3",
    "audio/prompt/zh_02.mp3" => "../../../assets/audio/prompt/zh_02.mp3",
    "audio/prompt/zh_03.mp3" => "../../../assets/audio/prompt/zh_03.mp3",
    "audio/prompt/zh_04.mp3" => "../../../assets/audio/prompt/zh_04.mp3",
    "audio/prompt/zh_05.mp3" => "../../../assets/audio/prompt/zh_05.mp3",
    "audio/prompt/zh_06.mp3" => "../../../assets/audio/prompt/zh_06.mp3",
    "audio/prompt/zh_07.mp3" => "../../../assets/audio/prompt/zh_07.mp3",
    "audio/prompt/zh_08.mp3" => "../../../assets/audio/prompt/zh_08.mp3",
    "audio/prompt/zh_09.mp3" => "../../../assets/audio/prompt/zh_09.mp3",
    "audio/prompt/zh_10.mp3" => "../../../assets/audio/prompt/zh_10.mp3",
    "audio/prompt/zh_11.mp3" => "../../../assets/audio/prompt/zh_11.mp3",
    "audio/prompt/zh_12.mp3" => "../../../assets/audio/prompt/zh_12.mp3",
    "audio/prompt/en_17.mp3" => "../../../assets/audio/prompt/en_17.mp3",
    "audio/prompt/en_18.mp3" => "../../../assets/audio/prompt/en_18.mp3",
    "audio/prompt/en_19.mp3" => "../../../assets/audio/prompt/en_19.mp3",
    "audio/prompt/en_20.mp3" => "../../../assets/audio/prompt/en_20.mp3",
    "audio/prompt/ma_15.mp3" => "../../../assets/audio/prompt/ma_15.mp3",
    "audio/prompt/ma_16.mp3" => "../../../assets/audio/prompt/ma_16.mp3",
    "audio/prompt/ma_17.mp3" => "../../../assets/audio/prompt/ma_17.mp3",
    "audio/prompt/ma_18.mp3" => "../../../assets/audio/prompt/ma_18.mp3",
    "audio/prompt/ma_19.mp3" => "../../../assets/audio/prompt/ma_19.mp3",
    "audio/prompt/ma_20.mp3" => "../../../assets/audio/prompt/ma_20.mp3",
    "audio/prompt/py_17.mp3" => "../../../assets/audio/prompt/py_17.mp3",
    "audio/prompt/py_18.mp3" => "../../../assets/audio/prompt/py_18.mp3",
    "audio/prompt/py_19.mp3" => "../../../assets/audio/prompt/py_19.mp3",
    "audio/prompt/py_20.mp3" => "../../../assets/audio/prompt/py_20.mp3",
    "audio/prompt/zh_15.mp3" => "../../../assets/audio/prompt/zh_15.mp3",
    "audio/prompt/zh_16.mp3" => "../../../assets/audio/prompt/zh_16.mp3",
    "audio/prompt/zh_17.mp3" => "../../../assets/audio/prompt/zh_17.mp3",
    "audio/prompt/zh_18.mp3" => "../../../assets/audio/prompt/zh_18.mp3",
    "audio/prompt/zh_19.mp3" => "../../../assets/audio/prompt/zh_19.mp3",
    "audio/prompt/zh_20.mp3" => "../../../assets/audio/prompt/zh_20.mp3",
}

#[derive(Clone)]
struct PendingAudio {
    audio_key: Option<String>,
    speak_text: Option<String>,
    speak_lang: String,
}

#[derive(Default)]
struct AudioState {
    current: Option<HtmlAudioElement>,
    object_url: Option<String>,
    generation: u64,
    pending: Option<PendingAudio>,
}

thread_local! {
    static STATE: RefCell<AudioState> = RefCell::new(AudioState::default());
}

fn clear_current(state: &mut AudioState) {
    if let Some(audio) = state.current.take() {
        let _ = audio.pause();
        audio.set_src("");
        let _ = audio.load();
    }
    if let Some(url) = state.object_url.take() {
        let _ = Url::revoke_object_url(&url);
    }
    if let Some(window) = web_sys::window() {
        if let Ok(synth) = window.speech_synthesis() {
            synth.cancel();
        }
    }
}

fn build_audio(bytes: &[u8]) -> Result<(HtmlAudioElement, String), JsValue> {
    let array = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::new();
    parts.push(&array);
    let options = BlobPropertyBag::new();
    options.set_type("audio/mpeg");
    let blob = Blob::new_with_u8_array_sequence_and_options(parts.as_ref(), &options)?;
    let url = Url::create_object_url_with_blob(&blob)?;
    let audio = HtmlAudioElement::new_with_src(&url)?;
    Ok((audio, url))
}

fn error_name(err: &JsValue) -> String {
    js_sys::Reflect::get(err, &JsValue::from_str("name"))
        .ok()
        .and_then(|name| name.as_string())
        .unwrap_or_default()
}

fn speak_fallback(generation: u64, pending: &PendingAudio) {
    let Some(text) = pending.speak_text.as_deref().filter(|t| !t.trim().is_empty()) else {
        return;
    };
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.generation != generation {
            return;
        }
        if let Some(window) = web_sys::window() {
            if let Ok(synth) = window.speech_synthesis() {
                synth.cancel();
                if let Ok(utterance) = SpeechSynthesisUtterance::new_with_text(text) {
                    utterance.set_lang(&pending.speak_lang);
                    utterance.set_rate(0.92);
                    synth.speak(&utterance);
                }
            }
        }
        state.pending = None;
    });
}

fn handle_play_failure(generation: u64, pending: PendingAudio, err: Option<JsValue>) {
    let name = err.as_ref().map(error_name).unwrap_or_default();
    if name == "NotAllowedError" {
        // Autoplay was blocked before the first user gesture: keep it pending so the
        // next click retries playback instead of giving up.
        return;
    }
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.generation != generation {
            return;
        }
        clear_current(&mut state);
    });
    speak_fallback(generation, &pending);
}

fn start_playback(state: &mut AudioState, generation: u64, pending: &PendingAudio) {
    let bytes = pending
        .audio_key
        .as_deref()
        .and_then(audio_bytes)
        .filter(|bytes| !bytes.is_empty());

    if let Some(bytes) = bytes {
        if let Ok((audio, url)) = build_audio(bytes) {
            state.current = Some(audio.clone());
            state.object_url = Some(url);
            match audio.play() {
                Ok(promise) => {
                    let pending = pending.clone();
                    spawn_local(async move {
                        match JsFuture::from(promise).await {
                            Ok(_) => {
                                STATE.with(|cell| {
                                    let mut state = cell.borrow_mut();
                                    if state.generation == generation {
                                        state.pending = None;
                                    }
                                });
                            }
                            Err(err) => handle_play_failure(generation, pending, Some(err)),
                        }
                    });
                    return;
                }
                Err(err) => {
                    handle_play_failure(generation, pending.clone(), Some(err));
                    return;
                }
            }
        }
    }

    speak_fallback(generation, pending);
}

/// Play the pre-generated MP3 for a question, falling back to Web Speech API.
pub fn play(audio_key: Option<&str>, speak_text: Option<&str>, speak_lang: &str) {
    let has_audio = audio_key.and_then(audio_bytes).is_some();
    let has_speech = speak_text.map(|t| !t.trim().is_empty()).unwrap_or(false);
    if !has_audio && !has_speech {
        stop();
        return;
    }

    let pending = PendingAudio {
        audio_key: audio_key.map(str::to_string),
        speak_text: speak_text.map(str::to_string),
        speak_lang: speak_lang.to_string(),
    };

    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        state.generation += 1;
        let generation = state.generation;
        clear_current(&mut state);
        state.pending = Some(pending.clone());
        start_playback(&mut state, generation, &pending);
    });
}

/// 作答前朗读题干：优先播放预生成的题干 mp3，缺失时回退到浏览器语音朗读中文题干。
pub fn play_prompt(prompt_audio_key: Option<&str>, prompt_text: &str) {
    play(prompt_audio_key, Some(prompt_text), "zh-CN");
}

/// Stop any audio that is currently playing and forget pending playback.
pub fn stop() {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        state.generation += 1;
        state.pending = None;
        clear_current(&mut state);
    });
}

/// Retry a blocked autoplay. Safe to call on every user gesture.
pub fn retry_pending() {
    let pending = STATE.with(|cell| cell.borrow().pending.clone());
    let Some(pending) = pending else {
        return;
    };
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        state.generation += 1;
        let generation = state.generation;
        clear_current(&mut state);
        start_playback(&mut state, generation, &pending);
    });
}
