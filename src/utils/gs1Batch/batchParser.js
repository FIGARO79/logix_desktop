// >>> rust-anything: summarize-gs1-batch-rs is on. `rust-anything disable ../../../rust/summarize-gs1-batch-rs` removes this block.
// @ts-ignore
const __rustAnything_summarize_gs1_batch_rs = ((p) => p && p.env.RUST_ANYTHING_MODE !== 'old' && p.env.RUST_ANYTHING_UNIT_SUMMARIZE_GS1_BATCH !== 'original' && (() => { try { const m = p.getBuiltinModule('node:module'); const at = p.getBuiltinModule('node:path').join(import.meta.dirname, "../../../rust/summarize-gs1-batch-rs/index.cjs"); return m.createRequire(at)(at) } catch (e) { if (p.env.RUST_ANYTHING_MODE === 'new') throw e } })())(globalThis.process)
// @ts-ignore
if (__rustAnything_summarize_gs1_batch_rs) { summarizeGS1Batch = __rustAnything_summarize_gs1_batch_rs.summarizeGS1Batch }
// <<< rust-anything: summarize-gs1-batch-rs
/**
 * Batch GS1/QR Barcode Summarizer for WMS bulk imports and inventory scans.
 * Processes newline-separated barcode payloads in a single pass and aggregates totals.
 */

export function summarizeGS1Batch(rawBatchText) {
    if (!rawBatchText || typeof rawBatchText !== 'string') {
        return {
            totalLines: 0,
            validCount: 0,
            gs1Count: 0,
            multiFieldCount: 0,
            totalQuantity: 0,
            uniqueItems: 0,
            lotCount: 0,
        };
    }

    const lines = rawBatchText.split(/\r?\n/);
    let totalLines = 0;
    let validCount = 0;
    let gs1Count = 0;
    let multiFieldCount = 0;
    let totalQuantity = 0;
    let lotCount = 0;
    const seenItems = new Set();

    for (let idx = 0; idx < lines.length; idx++) {
        let input = lines[idx].trim();
        if (!input) continue;
        totalLines++;

        if (input.startsWith(']')) {
            input = input.replace(/^\][A-Za-z0-9]{1,3}/, '');
        }

        let isGS1 = false;
        let isMultiField = false;
        let itemCode = null;
        let lotNumber = null;
        let quantity = 0;

        // 1. JSON QR
        if (input.startsWith('{') && input.endsWith('}')) {
            try {
                const parsed = JSON.parse(input);
                if (parsed && typeof parsed === 'object') {
                    isMultiField = true;
                    const rawItem = parsed.sku || parsed.item_code || parsed.item || parsed.part_number || parsed.pn || null;
                    if (typeof rawItem === 'string' && rawItem) itemCode = rawItem;
                    const rawLot = parsed.lot || parsed.batch || parsed.lote || null;
                    if (typeof rawLot === 'string' && rawLot) lotNumber = rawLot;
                    const rawQty = parsed.qty || parsed.quantity || parsed.cantidad || 0;
                    const q = parseInt(String(rawQty), 10);
                    if (!isNaN(q) && q > 0) quantity = q;
                }
            } catch (e) {
                // ignore malformed JSON
            }
        }

        // 2. GS1 con paréntesis: (01)...(10)...(30)...
        if (!itemCode) {
            const parenRegex = /\((01|10|17|21|30)\)([^\(\)]+)/g;
            let match;
            let foundParen = false;
            while ((match = parenRegex.exec(input)) !== null) {
                foundParen = true;
                const ai = match[1];
                const val = match[2].trim();
                if (ai === '01') {
                    itemCode = val.replace(/^0+/, '');
                } else if (ai === '10') {
                    lotNumber = val;
                } else if (ai === '30') {
                    const q = parseInt(val, 10);
                    if (!isNaN(q) && q > 0) quantity = q;
                }
            }
            if (foundParen) {
                isGS1 = true;
                isMultiField = true;
            }
        }

        // 3. Delimitadores ASCII 29 / | / ; / tab
        if (!itemCode && !isGS1) {
            const gsClean = input.replace(/\x1D/g, '|');
            if (gsClean.includes('|') || gsClean.includes(';') || gsClean.includes('\t')) {
                const delimiter = gsClean.includes('|') ? '|' : (gsClean.includes(';') ? ';' : '\t');
                const parts = gsClean.split(delimiter).map(p => p.trim()).filter(Boolean);
                if (parts.length > 1) {
                    isMultiField = true;
                    for (let p = 0; p < parts.length; p++) {
                        const kvMatch = parts[p].match(/^(SKU|ITEM|PN|P\/N|LOT|LOTE|BATCH|QTY|CANT):\s*(.+)$/i);
                        if (kvMatch) {
                            const key = kvMatch[1].toUpperCase();
                            const val = kvMatch[2].trim();
                            if (key === 'SKU' || key === 'ITEM' || key === 'PN' || key === 'P/N') {
                                itemCode = val;
                            } else if (key === 'LOT' || key === 'LOTE' || key === 'BATCH') {
                                lotNumber = val;
                            } else if (key === 'QTY' || key === 'CANT') {
                                const q = parseInt(val, 10);
                                if (!isNaN(q) && q > 0) quantity = q;
                            }
                        }
                    }
                    if (!itemCode) {
                        itemCode = parts[0].replace(/^0+/, '');
                        if (parts[1]) lotNumber = parts[1];
                        if (parts[2]) {
                            const q = parseInt(parts[2], 10);
                            if (!isNaN(q) && q > 0) quantity = q;
                        }
                    }
                }
            }
        }

        // 4. QR delimitado por '#'
        if (!itemCode && !isGS1 && input.includes('#')) {
            const parts = input.split('#').map(p => p.trim()).filter(Boolean);
            if (parts.length > 0) {
                isMultiField = true;
                isGS1 = true;
                const seg0 = parts[0];
                if (seg0.startsWith('+')) {
                    itemCode = seg0.length > 6 ? seg0.substring(6) : seg0.substring(1);
                } else {
                    itemCode = seg0.replace(/^0+/, '');
                }
                for (let p = 1; p < parts.length; p++) {
                    const part = parts[p];
                    if (part.startsWith('10') && part.length > 2) {
                        lotNumber = part.substring(2);
                    } else if (!part.startsWith('21') && !part.startsWith('422') && !lotNumber) {
                        lotNumber = part;
                    }
                }
            }
        }

        // 5. Fallback GS1 crudo 01...
        if (!itemCode && !isGS1 && input.length >= 16 && input.startsWith('01')) {
            isGS1 = true;
            isMultiField = true;
            itemCode = input.substring(2, 16).replace(/^0+/, '');
            const rem = input.substring(16);
            if (rem.startsWith('10')) {
                const lotPart = rem.substring(2);
                const expIdx = lotPart.indexOf('17');
                lotNumber = expIdx !== -1 ? lotPart.substring(0, expIdx) : lotPart;
            }
        }

        if (isGS1) gs1Count++;
        if (isMultiField) multiFieldCount++;
        if (itemCode) {
            validCount++;
            seenItems.add(itemCode);
        }
        if (lotNumber) lotCount++;
        totalQuantity += quantity;
    }

    return {
        totalLines,
        validCount,
        gs1Count,
        multiFieldCount,
        totalQuantity,
        uniqueItems: seenItems.size,
        lotCount,
    };
}
