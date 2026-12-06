import { parseGS1Barcode } from '../src/utils/gs1Parser.js';

const samples = [
  '{"sku": "ITEM123", "lot": "LOTE99", "qty": 10, "exp": "2027-05-01"}',
  'https://id.gs1.org/01/07701234567890/10/LOTE123/17/261231',
  '(01)07701234567890(10)LOTE123(17)261231(21)SER999(30)25',
  ']Q3(01)00001234567890(10)BATCH42(17)280115',
  'SKU:ABC-100|LOT:L2026|QTY:15|EXP:2027-12-31',
  '0000987654\x1DLOT77\x1D12',
  'PN:PART-55;LOTE:B88;CANT:4',
  '+Q3240SKU778899#10LOTE55#21SER001#422CN',
  '010770123456789010LOTE8817261231',
  ']C1010000000012345610BATCH99',
  'PLAIN-ITEM-CODE',
  '   ',
  '',
];

const ITERATIONS = 100000;
let parsedCount = 0;

for (let i = 0; i < ITERATIONS; i++) {
  for (let j = 0; j < samples.length; j++) {
    const res = parseGS1Barcode(samples[j]);
    if (res && res.itemCode) {
      parsedCount++;
    }
  }
}

console.log(`Parsed ${parsedCount} barcodes across ${ITERATIONS * samples.length} calls.`);
