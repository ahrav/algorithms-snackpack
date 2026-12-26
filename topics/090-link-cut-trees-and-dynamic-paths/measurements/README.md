# Native results

Source `4940a4da36377f2c926f216f0e6759f995c681ff`. The [receipt](EVIDENCE_RECEIPT.json)
lists the nine source files, archive locations relative to the automation
evidence store, binary hashes and environment records. Both transfers,
all archive members and the schedule were verified. Independent analysis
reproduced all 60 decisions. No failed attempts or duplicate splits.

Use Linux with Rust 1.99.0, Python 3, GNU objdump and taskset. From this crate
run the following commands with a fresh output directory.

```sh
bash measurements/native.sh /tmp/topic090-results
python3 -B measurements/reduce.py /tmp/topic090-results/times.csv
```

The driver used edition 2024, opt-level 3, native target and logical CPU 0.
Arm had 64 allowed CPUs and reported Neoverse V1 through rustc. x86 had
192 allowed CPUs on a Xeon Platinum 8488C. Both used Linux 6.12.120.
Both linked images contain separate splay, access and rotate routines.
Disassembly establishes the compiled paths. It gives no dynamic instruction
counts. No mechanism is attributed to a hardware counter.

Each cell used six paired blocks of eight processes, 1440 processes per
host. W is depth-first walk, P parent reversal, L link-cut, A duplicate W.
The tables show median [lower quartile, upper quartile] nanoseconds per
complete build, build plus first trace, or warm trace. See the [protocol](../BENCHMARK.md)
for assignment, workload definitions and the five percent decision rule.
The 512-vertex Arm first trace was unresolved even though P led by median.
Repeated build rows share initial shapes. Treat inconsistent choices there
as a reason to measure construction locally.

For a 4096-vertex line, link-cut used 262144 retained vector bytes after
replay, parent reversal 65536 and the walk 262240. Each output vector
held 12288 bytes. These sums exclude allocator overhead. Short query
distances alone do not bound how far Parents must reroot.

## Operation counts and retained vector bytes

```text
tiny Walk n=8 edits=64 paths=960 disconnected=0 built=608 retained=608 output=12288
tiny Parents n=8 edits=64 paths=960 disconnected=0 built=128 retained=128 output=12288
tiny LinkCut n=8 edits=64 paths=960 disconnected=0 built=480 retained=512 output=12288
short Walk n=64 edits=64 paths=960 disconnected=0 built=4192 retained=4192 output=12288
short Parents n=64 edits=64 paths=960 disconnected=0 built=1024 retained=1024 output=12288
short LinkCut n=64 edits=64 paths=960 disconnected=0 built=3616 retained=4096 output=12288
medium Walk n=512 edits=64 paths=960 disconnected=0 built=32864 retained=32864 output=12288
medium Parents n=512 edits=64 paths=960 disconnected=0 built=8192 retained=8192 output=12288
medium LinkCut n=512 edits=64 paths=960 disconnected=0 built=28704 retained=32768 output=12288
chain Walk n=4096 edits=64 paths=960 disconnected=0 built=262240 retained=262240 output=12288
chain Parents n=4096 edits=64 paths=960 disconnected=0 built=65536 retained=65536 output=12288
chain LinkCut n=4096 edits=64 paths=960 disconnected=0 built=229408 retained=262144 output=12288
star Walk n=4096 edits=64 paths=960 disconnected=0 built=294976 retained=393184 output=12288
star Parents n=4096 edits=64 paths=960 disconnected=0 built=65536 retained=65536 output=12288
star LinkCut n=4096 edits=64 paths=960 disconnected=0 built=229408 retained=229408 output=12288
balanced Walk n=4096 edits=64 paths=960 disconnected=0 built=262240 retained=262528 output=12288
balanced Parents n=4096 edits=64 paths=960 disconnected=0 built=65536 retained=65536 output=12288
balanced LinkCut n=4096 edits=64 paths=960 disconnected=0 built=229504 retained=229504 output=12288
local Walk n=4096 edits=64 paths=960 disconnected=0 built=262240 retained=262240 output=12288
local Parents n=4096 edits=64 paths=960 disconnected=0 built=65536 retained=65536 output=12288
local LinkCut n=4096 edits=64 paths=960 disconnected=0 built=229408 retained=262144 output=12288
hot Walk n=4096 edits=64 paths=960 disconnected=0 built=262240 retained=262240 output=12288
hot Parents n=4096 edits=64 paths=960 disconnected=0 built=65536 retained=65536 output=12288
hot LinkCut n=4096 edits=64 paths=960 disconnected=0 built=229408 retained=262144 output=12288
churn Walk n=4096 edits=512 paths=512 disconnected=0 built=262240 retained=262240 output=12288
churn Parents n=4096 edits=512 paths=512 disconnected=0 built=65536 retained=65536 output=12288
churn LinkCut n=4096 edits=512 paths=512 disconnected=0 built=229408 retained=262144 output=12288
split Walk n=4096 edits=64 paths=960 disconnected=480 built=262240 retained=262240 output=12288
split Parents n=4096 edits=64 paths=960 disconnected=480 built=65536 retained=65536 output=12288
split LinkCut n=4096 edits=64 paths=960 disconnected=480 built=229408 retained=245760 output=12288
```

## arm

| Shape | Boundary | W | P | L | A | Choice |
|---|---|---|---|---|---|---|
| tiny | build | 2012.0 [1992.2, 2035.5] | 643.5 [625.5, 665.2] | 2766.8 [2605.9, 2807.6] | 2010.5 [1985.1, 2067.8] | P |
| tiny | first | 47259.5 [46386.5, 48311.0] | 33056.5 [32715.5, 33289.1] | 244900.0 [244388.4, 245465.2] | 47322.5 [47169.2, 52169.6] | P |
| tiny | warm | 40995.8 [40417.5, 41490.4] | 29929.8 [29403.4, 30299.8] | 205549.5 [202119.4, 207487.9] | 40616.2 [40481.1, 41220.9] | P |
| short | build | 4881.2 [4790.9, 5395.4] | 4711.5 [4684.1, 4771.9] | 5684.2 [5535.0, 5779.5] | 4770.0 [4749.6, 4788.5] | unresolved |
| short | first | 215190.2 [214783.8, 215509.8] | 91619.8 [91428.0, 91753.4] | 551031.5 [546827.1, 558331.5] | 214472.5 [214188.2, 214709.9] | P |
| short | warm | 206928.0 [206504.6, 207100.9] | 84471.2 [84389.6, 84676.6] | 490949.2 [488116.0, 493553.0] | 207038.5 [206794.9, 207513.1] | P |
| medium | build | 31890.0 [31872.4, 32041.9] | 228861.8 [228583.6, 229294.0] | 33303.2 [32942.0, 34789.1] | 31909.0 [31899.9, 32359.5] | unresolved |
| medium | first | 1648043.2 [1645072.2, 1651346.5] | 795506.2 [790971.2, 799467.5] | 817461.8 [800127.6, 825782.8] | 1644603.5 [1640142.8, 1649401.0] | unresolved |
| medium | warm | 1607029.2 [1603684.2, 1614355.2] | 560698.5 [560277.4, 560821.5] | 719626.0 [718693.2, 721023.0] | 1609308.5 [1602743.2, 1612888.0] | P |
| chain | build | 286529.8 [284640.1, 287291.4] | 14287096.2 [14230895.1, 14322015.4] | 290321.2 [289459.8, 292867.6] | 288710.0 [287956.9, 292415.1] | unresolved |
| chain | first | 13087633.5 [13018932.0, 13140331.1] | 18568292.5 [18492629.1, 18628513.4] | 1433380.0 [1431490.0, 1442259.2] | 13046643.0 [13022564.1, 13070524.2] | L |
| chain | warm | 12783383.5 [12721501.4, 12853743.2] | 4255763.2 [4254956.1, 4257732.5] | 928951.5 [926495.9, 936004.2] | 12753509.2 [12729064.4, 12813494.8] | L |
| star | build | 300747.5 [299263.2, 301674.9] | 38360.2 [38174.4, 38521.4] | 204073.8 [203490.9, 204691.1] | 300804.8 [300178.2, 301940.1] | P |
| star | first | 8356832.8 [8353000.0, 8391297.0] | 52771.2 [52202.4, 57535.2] | 315695.0 [313607.5, 316308.8] | 8363088.2 [8325570.9, 8407926.4] | P |
| star | warm | 7969576.5 [7958483.1, 7989834.1] | 11333.0 [11154.6, 11638.9] | 108888.5 [108711.4, 109316.5] | 7953132.0 [7951005.5, 8127374.9] | P |
| balanced | build | 287300.5 [285710.8, 289434.4] | 65011.5 [64712.6, 65823.8] | 410343.8 [404931.8, 411962.2] | 286451.8 [285268.2, 286956.5] | P |
| balanced | first | 10049005.8 [9986390.4, 10102206.4] | 141244.8 [141185.9, 141559.4] | 1509805.5 [1504439.9, 1519485.5] | 10011296.8 [10001284.1, 10088778.6] | P |
| balanced | warm | 9701253.0 [9645022.6, 9740297.9] | 73389.8 [73141.1, 73656.4] | 1026922.8 [1025242.1, 1032516.9] | 9697899.2 [9639493.0, 9758263.8] | P |
| local | build | 288291.2 [285911.8, 292249.1] | 14256565.8 [14230842.2, 14284580.9] | 291090.2 [288780.4, 292056.9] | 288303.0 [285084.5, 292144.0] | unresolved |
| local | first | 6096363.5 [6088477.6, 6103281.1] | 16459900.2 [16457399.9, 16507047.8] | 1318368.0 [1314805.8, 1322605.2] | 6089281.8 [6077847.1, 6119947.1] | L |
| local | warm | 5832900.8 [5800983.2, 5874874.2] | 2229759.8 [2228242.0, 2231991.5] | 807061.0 [805662.5, 808799.2] | 5764831.5 [5748872.6, 5783388.0] | L |
| hot | build | 286226.2 [285569.5, 287833.6] | 14222053.5 [14218199.6, 14250723.4] | 291525.5 [290627.8, 292041.5] | 285093.5 [284390.0, 287237.0] | unresolved |
| hot | first | 25315185.5 [25299636.9, 25373840.0] | 26574348.5 [26549692.5, 26611100.1] | 434545.5 [433424.5, 437195.8] | 25381550.8 [25298694.1, 25425414.1] | L |
| hot | warm | 24975872.2 [24960366.6, 25007985.9] | 12307149.2 [12304666.2, 12334604.2] | 52317.5 [52115.8, 52470.1] | 24944223.2 [24921343.6, 25010761.1] | L |
| churn | build | 284769.8 [284467.2, 285250.4] | 14256803.2 [14217874.8, 14306709.9] | 290546.2 [289957.8, 290651.0] | 286175.2 [285345.8, 287550.4] | unresolved |
| churn | first | 6942360.0 [6939009.0, 7008345.0] | 17351045.0 [17290287.5, 17429539.6] | 1065814.2 [1062466.8, 1077050.6] | 6963930.0 [6947587.2, 6971098.0] | L |
| churn | warm | 6632994.5 [6622033.4, 6677566.5] | 3062462.2 [3060877.9, 3064015.5] | 558078.5 [554151.2, 562630.5] | 6645288.5 [6642164.6, 6647931.2] | L |
| split | build | 286531.5 [285267.1, 287671.4] | 14224036.5 [14219726.8, 14273572.8] | 289745.0 [289621.6, 291499.2] | 286651.8 [285682.6, 289252.9] | unresolved |
| split | first | 17061437.5 [16999561.5, 17109290.8] | 17741738.5 [17732267.9, 17771993.1] | 421887.0 [419895.1, 426157.4] | 16992590.2 [16966910.0, 17190522.2] | L |
| split | warm | 16692409.2 [16639674.0, 16715728.0] | 3478320.0 [3476545.6, 3480586.0] | 53685.2 [53453.6, 53978.0] | 16740647.8 [16688997.1, 16817197.2] | L |

## x86

| Shape | Boundary | W | P | L | A | Choice |
|---|---|---|---|---|---|---|
| tiny | build | 2494.2 [2482.1, 2503.4] | 761.8 [742.0, 793.5] | 2707.8 [2658.1, 2771.2] | 2547.0 [2489.1, 2577.1] | P |
| tiny | first | 47099.5 [46981.1, 47603.0] | 32651.8 [32600.4, 32758.2] | 255423.8 [249528.5, 260242.4] | 46972.5 [46846.8, 48062.0] | P |
| tiny | warm | 40368.2 [40313.1, 40459.8] | 28279.0 [28255.5, 28925.8] | 210667.5 [205248.8, 215467.9] | 40335.5 [40080.5, 41345.8] | P |
| short | build | 4561.0 [4521.9, 4597.5] | 4788.8 [4739.5, 4803.9] | 5406.8 [5387.8, 5410.4] | 4514.8 [4500.9, 4543.6] | unresolved |
| short | first | 197366.5 [197097.8, 197776.6] | 94112.2 [94050.6, 94218.1] | 567927.0 [566348.0, 577478.1] | 197131.0 [196815.1, 198197.2] | P |
| short | warm | 189143.0 [188697.2, 192853.1] | 86272.8 [86003.8, 86376.8] | 501702.8 [496295.6, 506908.5] | 188512.0 [188430.6, 189195.2] | P |
| medium | build | 28418.2 [28047.5, 28795.4] | 213570.0 [213314.5, 216348.9] | 31004.5 [30754.2, 31518.8] | 28533.0 [28096.8, 29000.4] | W |
| medium | first | 1464661.8 [1462270.5, 1465376.8] | 787468.2 [785311.0, 789614.2] | 840670.5 [835288.8, 851709.5] | 1465521.8 [1461876.9, 1467338.5] | P |
| medium | warm | 1435524.5 [1432465.2, 1438634.4] | 567960.5 [567526.8, 571782.8] | 744578.5 [735089.4, 758159.2] | 1433391.2 [1431798.5, 1436364.8] | P |
| chain | build | 242589.5 [240502.1, 263088.2] | 13226698.2 [13224689.8, 13311006.9] | 251319.2 [249981.0, 253008.9] | 244069.8 [240100.8, 257798.5] | unresolved |
| chain | first | 11796163.5 [11783410.6, 11812153.8] | 17605177.0 [17543326.2, 17685413.2] | 1454779.2 [1451920.1, 1460884.0] | 11800044.2 [11774598.1, 11902122.4] | L |
| chain | warm | 11533825.2 [11507621.4, 11563025.4] | 4319753.5 [4316679.1, 4375978.1] | 970904.0 [966411.2, 977110.1] | 11585948.0 [11529690.2, 11637915.8] | L |
| star | build | 252038.0 [250701.4, 253721.9] | 37932.2 [37702.1, 38017.2] | 180103.0 [179709.8, 184400.4] | 252133.0 [250720.5, 252619.6] | P |
| star | first | 11067920.8 [10945414.0, 11227035.4] | 51458.0 [51175.9, 51698.5] | 287364.5 [283148.9, 296039.6] | 10915739.8 [10902752.1, 11019753.0] | P |
| star | warm | 10634967.8 [10616471.1, 10746630.1] | 10722.5 [10626.5, 10800.1] | 98502.2 [97669.8, 99217.8] | 10619880.0 [10616935.5, 10629531.0] | P |
| balanced | build | 240040.0 [238287.0, 247593.5] | 48760.0 [48689.9, 48916.8] | 371379.0 [370409.6, 372597.8] | 242054.8 [239638.4, 250221.0] | P |
| balanced | first | 8520593.0 [8513140.9, 8548567.0] | 125717.8 [125330.8, 126217.6] | 1501348.0 [1494972.8, 1517439.1] | 8526687.2 [8479437.1, 8573309.6] | P |
| balanced | warm | 8283875.5 [8245247.8, 8320644.4] | 74291.5 [73902.6, 74794.0] | 1071738.0 [1066928.9, 1080249.9] | 8248555.0 [8202503.2, 8280214.6] | P |
| local | build | 239110.8 [238710.2, 241459.8] | 13231567.8 [13225677.6, 13270630.0] | 251276.0 [250048.2, 252143.0] | 238834.5 [237886.6, 239727.6] | unresolved |
| local | first | 5288578.0 [5267018.8, 5297365.5] | 15504939.0 [15495771.4, 15531540.8] | 1311750.0 [1306484.2, 1313793.0] | 5266493.5 [5253427.9, 5291318.0] | L |
| local | warm | 5030296.5 [5016619.6, 5051084.9] | 2257397.0 [2255927.5, 2262584.6] | 848345.0 [838649.6, 859325.9] | 5034472.5 [5028412.6, 5039847.2] | L |
| hot | build | 240733.2 [237986.2, 243450.2] | 13287507.2 [13271802.5, 13335604.5] | 250723.2 [250229.2, 251908.8] | 240037.5 [237827.6, 241287.8] | unresolved |
| hot | first | 23488557.0 [23435906.0, 23648123.9] | 26604457.0 [26317603.1, 26748408.5] | 401439.2 [392437.0, 405004.4] | 23509845.8 [23445513.0, 23563839.0] | L |
| hot | warm | 23199420.0 [23071958.2, 23213131.5] | 13322355.5 [13170844.0, 13412037.0] | 50995.2 [50874.4, 51071.5] | 23270108.0 [23088420.1, 23336094.9] | L |
| churn | build | 244739.8 [238337.2, 251313.6] | 13223350.8 [13221587.0, 13257807.8] | 251073.8 [249860.0, 253035.6] | 243070.8 [240262.0, 245335.8] | unresolved |
| churn | first | 6254686.2 [6230655.9, 6260800.2] | 16256620.5 [16251372.2, 16270857.5] | 1058020.8 [1042943.5, 1084194.6] | 6238753.5 [6235632.1, 6243693.6] | L |
| churn | warm | 5996808.0 [5983737.1, 6003032.1] | 3033105.8 [3029133.1, 3041639.9] | 575748.2 [574440.5, 579176.2] | 6005155.0 [5990130.9, 6018931.5] | L |
| split | build | 239927.8 [239812.8, 240198.8] | 13223413.0 [13220116.8, 13227950.9] | 257812.0 [254676.2, 257970.2] | 239170.8 [238541.8, 239479.9] | W |
| split | first | 14771977.0 [14753148.5, 14790282.4] | 16795816.2 [16782281.6, 16810725.2] | 377216.2 [373822.2, 383089.8] | 14781027.8 [14757793.1, 14810672.2] | L |
| split | warm | 14538650.5 [14522336.5, 14575861.8] | 3530322.0 [3518126.5, 3569561.0] | 49212.0 [49155.2, 49610.8] | 14525639.2 [14505372.8, 14561590.9] | L |
