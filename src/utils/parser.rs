use crate::enums::*;
use std::collections::{BTreeMap, HashMap};

pub fn parse_bencode(bytes: &Vec<u8>, cursor: &mut usize, info_start: &mut usize, info_end: &mut usize) -> Bencode {
    match bytes[*cursor] {
        b'i' => { // Integer ahead
            *cursor += 1;
            let mut curr_int: i64 = 0;
            while bytes[*cursor] != b'e' {
                curr_int = (curr_int * 10) + (bytes[*cursor] - b'0') as i64;
                *cursor += 1;
            }
            *cursor += 1;
            Bencode::Integer(curr_int)
        }
        b'l' => { // list ahead
            *cursor += 1;
            let mut list = vec![];
            while bytes[*cursor] != b'e' {
                list.push(parse_bencode(bytes, cursor, info_start, info_end));
            }
            *cursor += 1;
            Bencode::List(list)
        }
        b'd' => { // key-value pair ahead
            *cursor += 1;
            let mut dict = BTreeMap::<String, Bencode>::new();
            while bytes[*cursor] != b'e' {
                let key = match parse_bencode(bytes, cursor, info_start, info_end) {
                    Bencode::String(key) => key,
                    _ => panic!("invalid key error"),
                };
                if key == "info" { *info_start = *cursor }
                let value = parse_bencode(bytes, cursor, info_start, info_end);
                if key == "info" {*info_end = *cursor }
                dict.insert(key, value);
            }
            *cursor += 1;
            Bencode::Dictionary(dict)
        }
        b'0'..=b'9' => { // string ahead
            let mut length: usize = 0;
            while bytes[*cursor] != b':' {
                length = (length * 10) + (bytes[*cursor] - b'0') as usize;
                *cursor += 1;
            }
            *cursor += 1;
            let curr_string = bytes[*cursor..*cursor+length].to_vec();
            *cursor += length;
            match String::from_utf8(curr_string.clone()) {
                Ok(string) => Bencode::String(string),
                Err(_) => Bencode::Bytes(curr_string),
            }
        }
        _ => panic!("Invalid bencode character at position {}, {}", *cursor, bytes[*cursor])
    }
}