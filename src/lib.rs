#![allow(non_snake_case)]

#[macro_use]
extern crate gmod;

const MAX_RAND: u64 = 0xFFFF_FFFF;

fn crypt_rand_u32() -> Result<u64, getrandom::Error> {
    let mut buf = [0u8; 8];
    loop {
        getrandom::getrandom(&mut buf)?;
        let v = u64::from_ne_bytes(buf) & MAX_RAND;
        if v <= MAX_RAND {
            return Ok(v);
        }
    }
}

#[lua_function]
unsafe fn crypt_random(lua: gmod::lua::State) -> i32 {
    match crypt_rand_u32() {
        Ok(v) => {
            lua.push_number(v as f64 / MAX_RAND as f64);
            1
        }
        Err(_) => {
            lua.push_boolean(false);
            lua.push_string("Failed to generate random integer");
            2
        }
    }
}

#[gmod13_open]
fn gmod13_open(lua: gmod::lua::State) -> i32 {
    unsafe {
        lua.push_function(crypt_random);
        lua.set_global(lua_string!("CryptRandom"));
    }
    0
}

#[gmod13_close]
fn gmod13_close(_lua: gmod::lua::State) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn getrandom_is_wired_up() {
        crypt_rand_u32().expect("getrandom failed on the build host");
    }

    #[test]
    fn float_mapping_is_inclusive_unit_interval() {
        assert_eq!(0u64 as f64 / MAX_RAND as f64, 0.0);
        assert_eq!(MAX_RAND as f64 / MAX_RAND as f64, 1.0);
    }
}
