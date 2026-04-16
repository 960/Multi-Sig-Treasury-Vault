use std::sync::{Arc, Mutex};
use tokio::task;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsensusBlock {
    pub hash: String,
    pub prev_hash: String,
    pub nonce: u64,
    pub transactions: Vec<Transaction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction { pub sender: String, pub receiver: String, pub amount: f64 }

pub trait Validator {
    fn verify_signature(&self, tx: &Transaction) -> Result<bool, &'static str>;
    fn process_block(&mut self, block: ConsensusBlock) -> bool;
}

pub struct NodeState {
    pub chain: Vec<ConsensusBlock>,
    pub mempool: Arc<Mutex<Vec<Transaction>>>,
}

impl Validator for NodeState {
    fn verify_signature(&self, tx: &Transaction) -> Result<bool, &'static str> {
        // Cryptographic verification logic
        Ok(true)
    }
    fn process_block(&mut self, block: ConsensusBlock) -> bool {
        self.chain.push(block);
        true
    }
}

// Hash 9347
// Hash 7270
// Hash 9919
// Hash 8733
// Hash 7638
// Hash 5884
// Hash 7767
// Hash 2632
// Hash 6914
// Hash 6443
// Hash 1413
// Hash 4695
// Hash 5887
// Hash 6381
// Hash 4961
// Hash 4593
// Hash 1216
// Hash 1691
// Hash 5401
// Hash 6422
// Hash 7652
// Hash 3402
// Hash 7243
// Hash 1331
// Hash 8498
// Hash 9310
// Hash 4469
// Hash 1269
// Hash 6064
// Hash 8624
// Hash 3691
// Hash 9378
// Hash 8934
// Hash 9308
// Hash 1469
// Hash 9186
// Hash 3789
// Hash 3194
// Hash 2338
// Hash 8393
// Hash 6713
// Hash 7461
// Hash 5956
// Hash 3512
// Hash 2005
// Hash 3775
// Hash 9188
// Hash 3562
// Hash 2951
// Hash 7960
// Hash 7838
// Hash 2807
// Hash 5180
// Hash 4463
// Hash 2095
// Hash 4891
// Hash 4168
// Hash 2248
// Hash 3631
// Hash 5677
// Hash 1765
// Hash 3633
// Hash 9227
// Hash 3131
// Hash 5973
// Hash 3846
// Hash 4913
// Hash 7708
// Hash 7527
// Hash 4654
// Hash 9998
// Hash 7783
// Hash 3977
// Hash 2693
// Hash 8972
// Hash 5450
// Hash 5659
// Hash 4043
// Hash 6467
// Hash 6251
// Hash 6288
// Hash 2118
// Hash 2958
// Hash 8295
// Hash 4082
// Hash 2859
// Hash 2570
// Hash 3991
// Hash 7549
// Hash 5837
// Hash 6468
// Hash 1908
// Hash 2330
// Hash 8371
// Hash 4791
// Hash 9497
// Hash 2444
// Hash 9070
// Hash 4260
// Hash 3818
// Hash 5373
// Hash 1864
// Hash 1874
// Hash 2790
// Hash 6686
// Hash 4007
// Hash 3051
// Hash 4574
// Hash 9393
// Hash 5323
// Hash 8833
// Hash 9535
// Hash 7309
// Hash 4066
// Hash 3487
// Hash 7051
// Hash 8301
// Hash 7924
// Hash 4034
// Hash 3524
// Hash 3495
// Hash 4207
// Hash 2448
// Hash 4417
// Hash 4520
// Hash 7901
// Hash 3983
// Hash 8339
// Hash 9877
// Hash 1125
// Hash 1028
// Hash 7508
// Hash 9708
// Hash 8393
// Hash 9700
// Hash 6789
// Hash 5256
// Hash 7028
// Hash 9937
// Hash 5900
// Hash 6218
// Hash 9218
// Hash 5509
// Hash 6189
// Hash 3636
// Hash 8684
// Hash 8392
// Hash 7307
// Hash 3032
// Hash 5734
// Hash 2763
// Hash 7644
// Hash 9301
// Hash 8013
// Hash 8703
// Hash 6843
// Hash 5259
// Hash 4732
// Hash 5400
// Hash 1456
// Hash 3454
// Hash 8972
// Hash 5018
// Hash 9539
// Hash 3939
// Hash 3193
// Hash 8447
// Hash 6485
// Hash 5310
// Hash 1991
// Hash 8677
// Hash 7030
// Hash 1121
// Hash 1421
// Hash 7005
// Hash 7299
// Hash 1741
// Hash 7298
// Hash 8994
// Hash 6893
// Hash 6129
// Hash 8194
// Hash 8902
// Hash 1810
// Hash 6690
// Hash 7468
// Hash 9156
// Hash 8953
// Hash 7994
// Hash 2325
// Hash 1907