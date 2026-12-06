import { summarizeGS1Batch } from '../src/utils/gs1Batch/batchParser.js';

const baseSamples = [
  '{"sku": "ITEM123", "lot": "LOTE99", "qty": 10}',
  '(01)07701234567890(10)LOTE123(17)261231(21)SER999(30)25',
  ']Q3(01)00001234567890(10)BATCH42(17)280115(30)5',
  'SKU:ABC-100|LOT:L2026|QTY:15',
  '0000987654\x1DLOT77\x1D12',
  'PN:PART-55;LOTE:B88;CANT:4',
  '+Q3240SKU778899#10LOTE55#21SER001#422CN',
  '010770123456789010LOTE8817261231',
  ']C1010000000012345610BATCH99',
  'PLAIN-ITEM-CODE',
];

// Build 25 realistic batches of ~2000 lines each (~50,000 barcodes total)
const batches = [];
for (let b = 0; b < 25; b++) {
  const lines = [];
  for (let i = 0; i < 2000; i++) {
    const template = baseSamples[(i + b) % baseSamples.length];
    lines.push(template.replace('123', String(100 + ((i + b) % 500))));
  }
  batches.push(lines.join('\n'));
}

let totalValid = 0;
let totalQty = 0;
for (let round = 0; round < 20; round++) {
  for (let b = 0; b < batches.length; b++) {
    const summary = summarizeGS1Batch(batches[b]);
    totalValid += summary.validCount;
    totalQty += summary.totalQuantity;
  }
}

console.log(`Processed ${batches.length * 20} batches: ${totalValid} valid barcodes, totalQty=${totalQty}`);
