
const CONTRACT = "0x5549Ed1E008fEd5D7F242C60b524509E74DDA5EC";
const LIQUIDITY = "0xBbc6fC2e26dCdf41C6a7bD05ea2D15fdCcF9bDc4";

const RPCS = [
  "https://bsc-dataseed.bnbchain.org",
  "https://bsc-rpc.publicnode.com"
];

const SELECTORS = {
  decimals: "0x313ce567",
  totalSupply: "0x18160ddd",
  virtualTotalSupply: "0x13aecab1",
  balanceOf: "0x70a08231",
  stakedBalanceOf: "0x16765391",
  accruedInterestOf: "0x97005268"
};

function encodeAddressArg(selector, addr) {
  const clean = (addr || "").trim().replace(/^0x/i, "").toLowerCase();
  if (!/^[0-9a-f]{40}$/.test(clean)) {
    throw new Error("Invalid address parameter");
  }
  return selector + clean.padStart(64, "0");
}

function formatUnits(rawBigInt, decimals) {
  const d = Number(decimals);
  if (d === 0) return rawBigInt.toString();
  const base = 10n ** BigInt(d);
  const whole = rawBigInt / base;
  const frac = (rawBigInt % base)
    .toString()
    .padStart(d, "0")
    .replace(/0+$/, "");
  return frac ? `${whole.toString()}.${frac}` : whole.toString();
}

async function ethCall(data) {
  let lastErr;
  for (const rpc of RPCS) {
    try {
      const res = await fetch(rpc, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          jsonrpc: "2.0",
          id: 1,
          method: "eth_call",
          params: [{ to: CONTRACT, data }, "latest"]
        })
      });
      const json = await res.json();
      if (json.error) throw new Error(json.error.message);
      if (json.result && json.result !== "0x") return BigInt(json.result);
    } catch (err) {
      lastErr = err;
    }
  }
  throw lastErr || new Error("All RPCs failed");
}

export default {
  async fetch(request) {
    const headers = { "Content-Type": "application/json; charset=utf-8" };

    try {
      const params = new URL(request.url).searchParams;
      const fn = params.get("fn");
      const addr = params.get("addr");
      let data = params.get("data");

      if (fn === "circulatingSupply" || fn === "virtualCirculatingSupply") {
        const isVirtual = fn === "virtualCirculatingSupply";

        const [supply, available, staked, accrued, decimals] = await Promise.all([
          ethCall(isVirtual ? SELECTORS.virtualTotalSupply : SELECTORS.totalSupply),
          ethCall(encodeAddressArg(SELECTORS.balanceOf, LIQUIDITY)),
          ethCall(encodeAddressArg(SELECTORS.stakedBalanceOf, LIQUIDITY)),
          isVirtual
            ? ethCall(encodeAddressArg(SELECTORS.accruedInterestOf, LIQUIDITY))
            : Promise.resolve(0n),
          ethCall(SELECTORS.decimals)
        ]);

        const circulating = supply - available - staked - accrued;

        if (circulating < 0n) {
          throw new Error("Liquidity reserve exceeds total supply");
        }

        return new Response(formatUnits(circulating, decimals), {
          headers: { "Content-Type": "text/plain; charset=utf-8" }
        });
      }


      if (!data && fn) {
        if (
          fn === "balanceOf" ||
          fn === "stakedBalanceOf" ||
          fn === "accruedInterestOf"
        ) {
          data = encodeAddressArg(SELECTORS[fn], addr);
        } else if (SELECTORS[fn]) {
          data = SELECTORS[fn];
        }
      }

      if (!data) {
        return new Response(
          JSON.stringify({
            error: "Provide ?fn=... (with ?addr=0x... if needed) or ?data=0x..."
          }),
          { status: 400, headers }
        );
      }

      const raw = await ethCall(data);

      if (fn === "totalSupply" || fn === "virtualTotalSupply") {
        const decimals = Number(await ethCall(SELECTORS.decimals));
        return new Response(formatUnits(raw, decimals), {
          headers: { "Content-Type": "text/plain; charset=utf-8" }
        });
      }

      if (params.get("raw") === "1") {
        return new Response(JSON.stringify({ value: raw.toString() }), {
          headers
        });
      }

      const decParam = params.get("decimals");
      const decimals =
        decParam !== null
          ? Number(decParam)
          : Number(await ethCall(SELECTORS.decimals));

      return new Response(
        JSON.stringify({ value: formatUnits(raw, decimals) }),
        { headers }
      );

    } catch (err) {
      return new Response(JSON.stringify({ error: err.message }), {
        status: 400,
        headers
      });
    }
  }
};
