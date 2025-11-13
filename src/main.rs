use std::collections::HashMap;
use std::env;

use namada_sdk::PaymentAddress;
use namada_sdk::ibc::trace::ibc_token;
use namada_sdk::io::NullIo;
use namada_sdk::masp::ShieldedContext;
use namada_sdk::masp::fs::FsShieldedUtils;
use namada_sdk::masp::shielded_wallet::ShieldedApi;
use namada_sdk::masp_primitives::sapling::Diversifier;
use namada_sdk::token::Amount;
use tendermint_rpc::client::CompatMode as TmClientCompatMode;
use tendermint_rpc::client::HttpClient;

#[tokio::main]
async fn main() {
    let namada_basedir_path = env::args()
        .nth(1)
        .expect("expected 1st arg to be the namada basedir path");

    let mut ctx = ShieldedContext::new({
        let mut wallet = FsShieldedUtils::new(namada_basedir_path.into());
        wallet.load_confirmed().await.unwrap();
        wallet
    });

    let client = {
        let mut client = HttpClient::new("https://rpc.mainnet.siuuu.click").unwrap();
        client.set_compat_mode(TmClientCompatMode::V0_37);
        client
    };

    let ibc_tokens: Vec<_> = TRACE_PATHS.iter().map(ibc_token).collect();

    // NOTE: only run this once, as it is an expensive operation!
    ctx.precompute_asset_types(&client, ibc_tokens.iter().collect())
        .await
        .unwrap();

    // make sure the wallet has already been synced before running code below
    // vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv

    let vks: Vec<_> = ctx.pos_map.keys().copied().collect();

    if vks.is_empty() {
        println!("no vks in wallet");
        return;
    }

    for vk in vks {
        // NOTE: only using a payment address here for the sake
        // of displaying something
        let pa: PaymentAddress = vk.to_payment_address(DIVERSIFIER).unwrap().into();
        println!("processing {pa}");

        let Some(value_sum) = ctx
            .compute_exchanged_balance(&client, &NullIo, &vk)
            .await
            .unwrap()
        else {
            continue;
        };

        let mut token_balances = HashMap::new();

        for (asset_type, i128_value) in value_sum.components() {
            let asset_data = ctx
                .decode_asset_type(&client, *asset_type)
                .await
                .expect("failed decoding asset type");

            let balance: &mut Amount = token_balances.entry(asset_data.token).or_default();

            *balance = balance
                .checked_add(Amount::from_masp_denominated(
                    *i128_value as u64, // infallible conversion
                    asset_data.position,
                ))
                .unwrap();
        }

        if !token_balances.is_empty() {
            println!("  => {token_balances:#?}");
        } else {
            println!("  => null");
        }
    }
}

const DIVERSIFIER: Diversifier = Diversifier([0xa; 11]);

const TRACE_PATHS: &[&str] = &[
    "transfer/channel-1/uosmo",
    "transfer/channel-1/transfer/channel-208/wbtc-satoshi",
    "transfer/channel-1/transfer/channel-208/uusdt",
    "transfer/channel-1/transfer/channel-208/dai-wei",
    "transfer/channel-1/transfer/channel-208/busd-wei",
    "transfer/channel-1/transfer/channel-5/basecro",
    "transfer/channel-1/transfer/channel-208/wbnb-wei",
    "transfer/channel-1/transfer/channel-208/wmatic-wei",
    "transfer/channel-1/transfer/channel-208/wavax-wei",
    "transfer/channel-1/transfer/channel-72/uluna",
    "transfer/channel-1/transfer/channel-208/dot-planck",
    "transfer/channel-1/transfer/channel-88/uscrt",
    "transfer/channel-1/transfer/channel-72/uusd",
    "transfer/channel-1/transfer/channel-75/ustars",
    "transfer/channel-1/transfer/channel-113/uhuahua",
    "transfer/channel-1/transfer/channel-4/uxprt",
    "transfer/channel-1/transfer/channel-1/uakt",
    "transfer/channel-1/transfer/channel-2/udvpn",
    "transfer/channel-1/transfer/channel-95/boot",
    "transfer/channel-1/transfer/channel-165/usomm",
    "transfer/channel-1/transfer/channel-229/afet",
    "transfer/channel-1/transfer/channel-122/inj",
    "transfer/channel-1/transfer/channel-222/nhash",
    "transfer/channel-1/transfer/channel-251/uluna",
    "transfer/channel-1/transfer/channel-208/link-wei",
    "transfer/channel-1/transfer/channel-208/aave-wei",
    "transfer/channel-1/transfer/channel-208/shib-wei",
    "transfer/channel-1/transfer/channel-326/stuatom",
    "transfer/channel-1/transfer/channel-208/uaxl",
    "transfer/channel-1/transfer/channel-326/stuosmo",
    "transfer/channel-1/transfer/channel-557/umars",
    "transfer/channel-1/transfer/channel-208/cbeth-wei",
    "transfer/channel-1/transfer/channel-208/reth-wei",
    "transfer/channel-1/transfer/channel-208/wsteth-wei",
    "transfer/channel-1/transfer/channel-874/untrn",
    "transfer/channel-1/transfer/channel-2186/factory/wormhole14ejqjyq8um4p3xfqj74yld5waqljf88fz25yxnma0cngspxe3les00fpjx/8sYgCzLRJC3J7qPn2bNbx6PiGcarhyx8rBhVaNnfvHCA",
    "transfer/channel-1/transfer/channel-2186/factory/wormhole14ejqjyq8um4p3xfqj74yld5waqljf88fz25yxnma0cngspxe3les00fpjx/95mnwzvJZJ3fKz77xfGN2nR5to9pZmH8YNvaxgLgw5AR",
    "transfer/channel-1/transfer/channel-2186/factory/wormhole14ejqjyq8um4p3xfqj74yld5waqljf88fz25yxnma0cngspxe3les00fpjx/8iuAc6DSeLvi2JDUtwJxLytsZT8R19itXebZsNReLLNi",
    "transfer/channel-1/transfer/channel-2186/factory/wormhole14ejqjyq8um4p3xfqj74yld5waqljf88fz25yxnma0cngspxe3les00fpjx/46YEtoSN1AcwgGSRoWruoS6bnVh8XpMp5aQTpKohCJYh",
    "transfer/channel-1/transfer/channel-2186/factory/wormhole14ejqjyq8um4p3xfqj74yld5waqljf88fz25yxnma0cngspxe3les00fpjx/5wS2fGojbL9RhGEAeQBdkHPUAciYDxjDTMYvdf9aDn2r",
    "transfer/channel-1/transfer/channel-2186/factory/wormhole14ejqjyq8um4p3xfqj74yld5waqljf88fz25yxnma0cngspxe3les00fpjx/GGh9Ufn1SeDGrhzEkMyRKt5568VbbxZK2yvWNsd6PbXt",
    "transfer/channel-1/transfer/channel-2186/factory/wormhole14ejqjyq8um4p3xfqj74yld5waqljf88fz25yxnma0cngspxe3les00fpjx/5BWqpR48Lubd55szM5i62zK7TFkddckhbT48yy6mNbDp",
    "transfer/channel-1/transfer/channel-750/uusdc",
    "transfer/channel-1/factory/osmo1s794h9rxggytja3a4pmwul53u98k06zy2qtrdvjnfuxruh7s8yjs6cyxgd/ucdt",
    "transfer/channel-1/transfer/channel-6994/utia",
    "transfer/channel-1/transfer/channel-6787/adydx",
    "transfer/channel-1/transfer/channel-2716/FX",
    "transfer/channel-1/transfer/channel-6897/usat",
    "transfer/channel-1/transfer/channel-874/factory/neutron1ug740qrkquxzrk2hh29qrlx3sktkfml3je7juusc2te7xmvsscns0n2wry/wstETH",
    "transfer/channel-1/factory/osmo1f5vfcph2dvfeqcqkhetwv75fda69z7e5c2dldm3kvgj23crkv6wqcn47a0/umilkTIA",
    "transfer/channel-1/factory/osmo1z0qrq605sjgcqpylfl4aa6s90x738j7m58wyatt0tdzflg2ha26q67k743/wbtc",
    "transfer/channel-1/factory/osmo17fel472lgzs87ekt9dvk0zqyh5gl80sqp4sk4n/LAB",
    "transfer/channel-1/factory/osmo1s3l0lcqc7tu0vpj6wdjz9wqpxv8nk6eraevje4fuwkyjnwuy82qsx3lduv/boneOsmo",
    "transfer/channel-1/factory/osmo1em6xs47hd82806f5cxgyufguxrrc7l0aqx7nzzptjuqgswczk8csavdxek/alloyed/allUSDT",
    "transfer/channel-1/factory/osmo1z6r6qdknhgsc0zeracktgpcxf43j6sekq07nw8sxduc9lg0qjjlqfu25e3/alloyed/allBTC",
    "transfer/channel-1/transfer/channel-208/arbitrum-weth-wei",
    "transfer/channel-1/transfer/channel-208/base-weth-wei",
    "transfer/channel-1/transfer/channel-208/polygon-weth-wei",
    "transfer/channel-1/factory/osmo1k6c8jln7ejuqwtqmay3yvzrg3kueaczl96pk067ldg8u835w0yhsw27twm/alloyed/allETH",
    "transfer/channel-1/factory/osmo1n3n75av8awcnw4jl62n3l48e6e4sxqmaf97w5ua6ddu4s475q5qq9udvx4/alloyed/allSOL",
    "transfer/channel-1/factory/osmo14mafhhp337yjj2aujplawz0tks6jd2lel4hkwz4agyzhvvztzaqsqzjq8x/alloyed/allTRX",
    "transfer/channel-1/factory/osmo1nufyzqlm8qhu2w7lm0l4rrax0ec8rsk69mga4tel8eare7c7ljaqpk2lyg/alloyed/allOP",
    "transfer/channel-1/transfer/channel-208/op-wei",
    "transfer/channel-1/factory/osmo1f588gk9dazpsueevdl2w6wfkmfmhg5gdvg2uerdlzl0atkasqhsq59qc6a/alloyed/allSHIB",
    "transfer/channel-1/factory/osmo1p7x454ex08s4f9ztmm7wfv7lvtgdkfztj2u7v7fezfcauy85q35qmqrdpk/alloyed/allARB",
    "transfer/channel-1/factory/osmo18zdw5yvs6gfp95rp74qqwug9yduw2fyr8kplk2xgs726s9axc5usa2vpgw/alloyed/allLINK",
    "transfer/channel-1/factory/osmo1nnlxegt0scm9qkzys9c874t0ntapv4epfjy2w49c0xdrp3dr0v4ssmelzx/alloyed/allPEPE",
    "transfer/channel-1/factory/osmo1r53fx9fvcdzncrs7zkn4gw5vfelx5gk8k5wc6wqha2jpkh992rusr5tk02/alloyed/allDOT",
    "transfer/channel-1/transfer/channel-874/factory/neutron1ndu2wvkrxtane8se2tr48gv7nsm46y5gcqjhux/MARS",
    "transfer/channel-1/factory/osmo12lnwf54yd30p6amzaged2atln8k0l32n7ncxf04ctg7u7ymnsy7qkqgsw4/alloyed/allTON",
    "transfer/channel-1/transfer/channel-79840/stBTC",
    "transfer/channel-1/factory/osmo1myv2g72h8dan7n4hx7stt3mmust6ws03zh6gxc7vz4hpmgp5z3lq9aunm9/AVAIL.rt",
    "transfer/channel-1/factory/osmo10c4y9csfs8q7mtvfg4p9gd8d0acx0hpc2mte9xqzthd7rd3348tsfhaesm/sICP-icrc-ckBTC",
    "transfer/channel-1/transfer/channel-208/uni-wei",
    "transfer/channel-1/factory/osmo1eqjda4pc6e09jtxzxggf6jl3jye2yn453ja58we5gxwzmf5ah28qvlnaz8/alloyed/allUNI",
    "transfer/channel-1/transfer/channel-82819/uint3",
    "transfer/channel-1/transfer/channel-82819/factory/int31zlefkpe3g0vvm9a4h0jf9000lmqutlh99h7fsd/dogecoin-doge",
    "transfer/channel-1/transfer/channel-82819/factory/int31zlefkpe3g0vvm9a4h0jf9000lmqutlh99h7fsd/bitcoin-btc",
    "transfer/channel-1/transfer/channel-82819/factory/int31zlefkpe3g0vvm9a4h0jf9000lmqutlh99h7fsd/bitcoin-cash-bch",
    "transfer/channel-1/transfer/channel-82819/factory/int31zlefkpe3g0vvm9a4h0jf9000lmqutlh99h7fsd/litecoin-ltc",
    "transfer/channel-1/transfer/channel-208/arbitrum-uusdt",
    "transfer/channel-1/transfer/channel-208/polygon-uusdt",
    "transfer/channel-1/transfer/channel-208/cbbtc-satoshi",
    "transfer/channel-1/transfer/channel-208/lbtc-satoshi",
    "transfer/channel-1/factory/osmo10pk4crey8fpdyqd62rsau0y02e3rk055w5u005ah6ly7k849k5tsf72x40/alloyed/allDOGE",
    "transfer/channel-1/factory/osmo1csp8fk353hnq2tmulklecxpex43qmjvrkxjcsh4c3eqcw2vjcslq5jls9v/alloyed/allLTC",
    "transfer/channel-1/factory/osmo1cranx3twqxfrgeqvgsu262gy54vafpc9xap6scye99v244zl970s7kw2sz/alloyed/allBCH",
    "transfer/channel-1/transfer/channel-85077/uom",
    "transfer/channel-1/transfer/channel-94814/uatone",
    "transfer/channel-1/factory/osmo1n6asrjy9754q8y9jsxqf557zmsv3s3xa5m9eg5/uspice",
    "transfer/channel-1/factory/osmo1qnglc04tmhg32uc4kxlxh55a5cmhj88cpa3rmtly484xqu82t79sfv94w0/alloyed/allXRP",
    "transfer/channel-1/transfer/channel-89321/uxion",
    "transfer/channel-1/factory/osmo1ss0n3ghv5rr4z4y54fnkprc69tegmdm3ejlkgr2z4utnyg7eljgs9pztvs/alloyed/allFIL",
    "transfer/channel-1/transfer/channel-82819/factory/int31zlefkpe3g0vvm9a4h0jf9000lmqutlh99h7fsd/ton-ton",
    "transfer/channel-1/factory/osmo10c4y9csfs8q7mtvfg4p9gd8d0acx0hpc2mte9xqzthd7rd3348tsfhaesm/sICP-native-ICP",
    "transfer/channel-1/transfer/channel-91017/uelys",
    "transfer/channel-1/transfer/channel-113/factory/chihuahua1mzcfzh4ufk2cta59pm9a6wdyvv8c4v5epqzj46/Chihuahua",
    "transfer/channel-1/transfer/channel-874/factory/neutron1ut4c6pv4u6vyu97yw48y8g7mle0cat54848v6m97k977022lzxtsaqsgmq/udtia",
    "transfer/channel-1/factory/osmo1nqu7rc5mj5p2cgyfp7gl3lw7kw99cltple3xtzl2cs5fyw0r2tasr7xv48/alloyed/allSUI",
    "transfer/channel-1/factory/osmo1zynnzvwdu72zc4mxqnnp348ksfmayldqyfs8khdud3myr7m5h8nsqwta2v/alloyed/allAPT",
    "transfer/channel-1/factory/osmo1zetxzc5nka4jm203ljjtjf933jwjh45ge6spfeef447rnnhqxc4qrazrcz/alloyed/allBNB",
    "transfer/channel-1/factory/osmo1zem8r6dv6u38f6qpg546zy30946av8h5srgug0s4gcyy6cfecf3seac083/alloyed/allDYDX",
    "transfer/channel-1/factory/osmo1mdvn6lmykp2z345ncpf647dztslyll8cyhwj9pltrc0lf7nva3cqvrp6qs/alloyed/allFET",
    "transfer/channel-1/transfer/channel-98416/unil",
    "transfer/channel-1/transfer/channel-101635/ubbn",
    "transfer/channel-1/transfer/channel-0/transfer/channel-1340/uclbtc",
    "transfer/channel-1/transfer/channel-0/transfer/08-wasm-1369/0x7a56e1c57c7475ccf742a1832b028f0456652f97",
    "transfer/channel-1/transfer/channel-102122/uinit",
    "transfer/channel-1/transfer/channel-89298/umilk",
    "transfer/channel-1/transfer/channel-0/transfer/08-wasm-1369/0x2260fac5e5542a773aa44fbcfedf7c193bc2c599",
    "transfer/channel-1/transfer/channel-0/transfer/08-wasm-1369/0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2",
    "transfer/channel-1/transfer/channel-0/transfer/08-wasm-1369/0xdac17f958d2ee523a2206206994597c13d831ec7",
    "transfer/channel-1/transfer/channel-82819/factory/int31zlefkpe3g0vvm9a4h0jf9000lmqutlh99h7fsd/solana-sol",
    "transfer/channel-1/transfer/channel-94814/uphoton",
    "transfer/channel-1/transfer/channel-82819/factory/int31zlefkpe3g0vvm9a4h0jf9000lmqutlh99h7fsd/xrpl-xrp",
    "transfer/channel-1/transfer/channel-750/uusdn",
];
