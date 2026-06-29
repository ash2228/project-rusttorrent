use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone)]
pub enum Bencode {
    Integer(i64),
    String(String),
    Bytes(Vec<u8>),
    List(Vec<Bencode>),
    Dictionary(BTreeMap<String, Bencode>),
}

impl Bencode {
    pub fn into_string(self) -> String {
        match self {
            Bencode::String(i) => i.to_string(),
            _ => panic!("Not an integer"),
        }
    }
    pub fn into_string_vec(&self) -> Vec<String> {
        match self {
            Bencode::String(i) => vec![i.to_string()],
            _ => panic!("Not a string"),
        }
    }

    pub fn as_list_list(&self) -> &Vec<Bencode> {
        match self {
            Bencode::List(l) => l,
            _ => panic!("Not a list"),
        }
    }

    pub fn into_i64(self) -> i64 {
        match self {
            Bencode::Integer(i) => i,
            _ => panic!("Not an integer"),
        }
    }

    pub fn into_dict(self) -> BTreeMap<String, Bencode> {
        match self {
            Bencode::Dictionary(d) => d,
            _ => panic!("Not a dictionary"),
        }
    }

    pub fn as_i64(&self) -> i64 {
        match self {
            Bencode::Integer(i) => *i,
            _ => panic!("Not an integer"),
        }
    }

    pub fn as_u8_vec(&self) -> &Vec<u8> {
        match self {
            Bencode::Bytes(b) => b,
            _ => panic!("Not bytes"),
        }
    }

    pub fn as_dict_ref(&self) -> &BTreeMap<String, Bencode> {
        match self {
            Bencode::Dictionary(d) => d,
            _ => panic!("Not a dictionary"),
        }
    }

    pub fn as_string(&self) -> &String {
        match self {
            Bencode::String(i) => i,
            _ => panic!("Not a string"),
        }
    }
}
