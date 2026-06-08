use crate::{
    block::{Block, MAX_BLOCK_BYTES},
    serialization::{
        CompactSizeMessage, SerializationError, ZcashDeserialize, ZcashDeserializeInto,
        ZcashSerialize,
    },
    work::equihash::{Solution, SOLUTION_SIZE},
};

use super::super::*;

/// Includes the 32-byte nonce.
const EQUIHASH_SOLUTION_BLOCK_OFFSET: usize = equihash::Solution::INPUT_LENGTH + 32;

/// Includes the 3-byte equihash length field.
const BLOCK_HEADER_LENGTH: usize = EQUIHASH_SOLUTION_BLOCK_OFFSET + 3 + equihash::SOLUTION_SIZE;

#[test]
fn equihash_solution_test_vectors() {
    let _init_guard = zebra_test::init();

    for block in zebra_test::vectors::BLOCKS.iter() {
        let solution_bytes = &block[EQUIHASH_SOLUTION_BLOCK_OFFSET..BLOCK_HEADER_LENGTH];

        let solution = solution_bytes
            .zcash_deserialize_into::<equihash::Solution>()
            .expect("Test vector EquihashSolution should deserialize");

        let mut data = Vec::new();
        solution
            .zcash_serialize(&mut data)
            .expect("Test vector EquihashSolution should serialize");

        assert_eq!(solution_bytes.len(), data.len());
        assert_eq!(solution_bytes, data.as_slice());
    }
}

#[test]
fn equihash_solution_test_vectors_are_valid() -> color_eyre::eyre::Result<()> {
    let _init_guard = zebra_test::init();

    for block in zebra_test::vectors::BLOCKS.iter() {
        let block =
            Block::zcash_deserialize(&block[..]).expect("block test vector should deserialize");

        block.header.solution.check(&block.header)?;
    }

    Ok(())
}

/// Real Zclassic post-fork block headers that use the Equihash (192,7) solution, captured
/// from `zclassicd` via `getblock <hash> 0`. Zclassic switches from Equihash (200,9) to
/// (192,7) at the BUBBLES upgrade height (585318), where the solution shrinks from 1344 to
/// 400 bytes. Each entry is `(block_hash, header_hex)` where `header_hex` is the 543-byte
/// header (140-byte header + 3-byte CompactSize + 400-byte solution).
static ZCLASSIC_EQUIHASH_192_7_HEADERS: &[(&str, &str)] = &[
    // Height 585318 — the first block at the (192,7) fork.
    (
        "00000000e5dedaf4599c440b8ec2d493a1e2989989b737998b1da9f1bba646fd",
        "04000000f39f62bf49dadcc1f37fb0503216a2570839d81f4c567df43616e0fe00000000b08d957e4dc3b9763a0da9ee21cae612ebc882d9fb0c3608327082ea5b074147f18ba33867a193914444f3f299172c973e0738377c2df387bbda6654c54bc048030a705d6209011d2800000a00000000000000000000000000000000000000000000000030252600fd900102b801ff2e5bc841c869481962fa17b6973d633f1f3df34430058c1415111dc275b2c5f0d614c96e56601eef89d8dbd7120c12c6bdd3b28daefc951fd7ead3fb024caa224e7bdb2f8c7a2f2986bd66d296ccfaee68c4c5a7a7d47c2e3c623da425ba3eee1ced77fb98eda48d2afd8b8db53126ae28a9bda05ed98a9e691e4c144622bf8a15e08fddf173bc14ed6ccd0a075cb39f79881de828ce53a472d7663f5df013a49c1d69cb72cd1591f13c4c79ebd9ee8d82de839fbc8a60fda1054f97118bae7e7bde1d9e0384e8ba21e94865611e50fd61cfa3bae63d6cb973ded4d2da2ae0f648c8becf047390c8b8c85dddcceb9eeefd949bbdc5d105bfb6db44f7c989301a833140dc34cc66eddd992889cfe836098ed4b525a2157902d864ac82c22bf62a46d549275d660e320741becbf60f0215fc5b72fc26172afe07c451e4b4096480383a3a7771293726550675b26856c9391c55d65ec588517295e70c8e616ad41adada669be1d3b94915151af54e7a026394a8ba2f1f529c8abba05065f964ba32fbab1c32dd68d9acc099159b",
    ),
    // Height 700000 — a later (192,7) block, well past the fork.
    (
        "0000006742849baa2fc3a14bca5d2de7624d2a1435de1198fcbfa86a499a4f89",
        "04000000d26f7d19df11c38066b55c09acb6a367fc7e851ea88f1e17635c7b0ebc0000003f1ee5e3bca2d9ea6315b4247ee48608124ac6e14d1d3fde5dd9b3c32d2a356aa8cc51293c1df31bfd5bbd261be89595ecb04c2076ac32ae9a14dc3b98f22f1059fa7c5e4446011e4c00002700000000000000000000000000000000000000000000000022d20200fd9001000beb705c903473a07d2458f15460d5fd74ba1fd6cb5a8ccd01a65e8971bae1f9fe1d0898c36282fc29a6c946a0b6c8059603d6f3cd1088429e26e9d1e811f5a069358b88d85b77e5d345151a4e7f858c315329db8578231907cb3ef8c617ee8ff0e01703991716f38665b4a3d36a55080f444522780ecba01fe1c86d075d779e82e95ab74374b58db4298c8441cb5133bf490867c60d83139547cb48eedb6597e17378f409d3f710eae34d395c6b2f1a68c6c9f1ebd7547e271f73e5ceaecee9b2033fcd49e63b054df6c6400df1845c7d7e09b147741104f1ec963c8f1027c8187cbfb32532e8e3ec7777c2f58d6295b64ccedd3bc7a99cb606f8fae7e15982a914be45cc050286150a10c6a6f281f355b123cf9f4a9ca61bd822baa2fa440f6a43ed7f69ff5923e485ee1072033cd228512b1009a940f255f53aa5f0575cb1afcc3fc3275945f0361062cea3b346e563aff18e8391f366d3f1c4ddb510b8bcddaf7f2940c49e4fb14304046f33f7193652b5df26a3227d215c8dbe9542fcd53befa4a2b47edb940e2ca3eb3329e2",
    ),
];

#[test]
fn zclassic_equihash_192_7_solution_is_valid() -> color_eyre::eyre::Result<()> {
    use crate::block::{Hash, Header};

    let _init_guard = zebra_test::init();

    for (expected_hash, header_hex) in ZCLASSIC_EQUIHASH_192_7_HEADERS {
        let header_bytes = hex::decode(header_hex).expect("hard-coded header hex is valid");
        let header = Header::zcash_deserialize(&header_bytes[..])
            .expect("Zclassic post-fork header should deserialize");

        // The 400-byte solution must select the Equihash (192,7) variant.
        assert!(
            matches!(header.solution, Solution::Zclassic(_)),
            "post-fork header should use the Zclassic Equihash (192,7) solution variant",
        );

        // The (192,7) Equihash solution must validate against the header.
        header.solution.check(&header)?;

        // The header (including its solution) must hash to the block hash reported by zclassicd.
        let expected: Hash = expected_hash.parse().expect("hard-coded hash parses");
        assert_eq!(
            Hash::from(&header),
            expected,
            "header should hash to the zclassicd block hash",
        );
    }

    Ok(())
}

static EQUIHASH_SIZE_TESTS: &[usize] = &[
    0,
    1,
    SOLUTION_SIZE - 1,
    SOLUTION_SIZE,
    SOLUTION_SIZE + 1,
    (MAX_BLOCK_BYTES - 1) as usize,
    MAX_BLOCK_BYTES as usize,
];

#[test]
fn equihash_solution_size_field() {
    let _init_guard = zebra_test::init();

    for size in EQUIHASH_SIZE_TESTS.iter().copied() {
        let mut data = Vec::new();

        let size: CompactSizeMessage = size
            .try_into()
            .expect("test size fits in MAX_PROTOCOL_MESSAGE_LEN");
        size.zcash_serialize(&mut data)
            .expect("CompactSize should serialize");
        data.resize(data.len() + SOLUTION_SIZE, 0);

        let result = Solution::zcash_deserialize(data.as_slice());
        if size == SOLUTION_SIZE.try_into().unwrap() {
            result.expect("Correct size field in EquihashSolution should deserialize");
        } else {
            result.expect_err("Wrong size field in EquihashSolution should fail on deserialize");
        }
    }
}

#[test]
fn equihash_solution_rejects_oversize_compactsize_before_allocating() {
    let _init_guard = zebra_test::init();

    let mut data = Vec::new();
    let oversize: CompactSizeMessage = (SOLUTION_SIZE + 1)
        .try_into()
        .expect("fits in MAX_PROTOCOL_MESSAGE_LEN");
    oversize
        .zcash_serialize(&mut data)
        .expect("CompactSize should serialize");

    let err = Solution::zcash_deserialize(data.as_slice())
        .expect_err("oversize equihash CompactSize must fail to deserialize");

    // This is fragile, but the only current way to check if the deserializer
    // rejected the size before allocating.
    // If this fails, double check if the message error has not changed.
    assert!(
        matches!(
            err,
            SerializationError::Parse("incorrect equihash solution size"),
        ),
        "expected size-rejection Parse error, got: {err:?}",
    );
}
