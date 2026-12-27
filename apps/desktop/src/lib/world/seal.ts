/**
 * Notes that only two people can read. Each computer makes a pair of keys for each shared world; half of it goes to the room and the other half never
 * leaves. The server keeps what is sealed and cannot open it. Whoever runs a server could still hand out a false half: the code of a talk is how two
 * people find out, by comparing it outside of the game.
 */
const NAME = "superpolitical.seal.";
const curve = { name: "ECDH", namedCurve: "P-256" } as const;
const encode = (bytes: ArrayBuffer | Uint8Array) => btoa(String.fromCharCode(...new Uint8Array(bytes)));
const decode = (text: string) => Uint8Array.from(atob(text), (letter) => letter.charCodeAt(0));

export interface Pair {
  open: string;
  secret: CryptoKey;
}

/** The keys of this computer for a world. They are made once. */
export async function pairOf(world: string): Promise<Pair> {
  const kept = localStorage.getItem(NAME + world);
  if (kept) {
    try {
      const { open, secret } = JSON.parse(kept) as { open: string; secret: JsonWebKey };
      return { open, secret: await crypto.subtle.importKey("jwk", secret, curve, false, ["deriveKey", "deriveBits"]) };
    } catch {
      // What was kept is damaged: another pair is made, and the old notes stay closed.
    }
  }
  const made = await crypto.subtle.generateKey(curve, true, ["deriveKey", "deriveBits"]);
  const open = encode(await crypto.subtle.exportKey("raw", made.publicKey));
  localStorage.setItem(
    NAME + world,
    JSON.stringify({ open, secret: await crypto.subtle.exportKey("jwk", made.privateKey) }),
  );
  return { open, secret: made.privateKey };
}

async function between(own: Pair, other: string): Promise<CryptoKey> {
  const theirs = await crypto.subtle.importKey("raw", decode(other), curve, false, []);
  const bits = await crypto.subtle.deriveBits({ name: "ECDH", public: theirs }, own.secret, 256);
  const base = await crypto.subtle.importKey("raw", bits, "HKDF", false, ["deriveKey"]);
  const info = new TextEncoder().encode("superpolitical note 1");
  return crypto.subtle.deriveKey(
    { name: "HKDF", hash: "SHA-256", salt: new Uint8Array(32), info },
    base,
    { name: "AES-GCM", length: 256 },
    false,
    ["encrypt", "decrypt"],
  );
}

export async function seal(own: Pair, other: string, text: string): Promise<string> {
  const iv = crypto.getRandomValues(new Uint8Array(12));
  const sealed = await crypto.subtle.encrypt(
    { name: "AES-GCM", iv },
    await between(own, other),
    new TextEncoder().encode(text),
  );
  return `${encode(iv)}.${encode(sealed)}`;
}

/** The words of a note, or null when it is not for this computer or somebody touched it. */
export async function unseal(own: Pair, other: string, note: string): Promise<string | null> {
  try {
    const [iv, sealed] = note.split(".").map(decode) as [Uint8Array<ArrayBuffer>, Uint8Array<ArrayBuffer>];
    return new TextDecoder().decode(
      await crypto.subtle.decrypt({ name: "AES-GCM", iv }, await between(own, other), sealed),
    );
  } catch {
    return null;
  }
}

/** Twelve numbers that are the same on both sides only when nobody is in the middle. */
export async function codeOf(one: string, other: string): Promise<string> {
  const both = new TextEncoder().encode([one, other].sort().join(" "));
  const print = new Uint8Array(await crypto.subtle.digest("SHA-256", both));
  return [0, 1, 2]
    .map((at) =>
      String(((print[at * 3]! << 16) | (print[at * 3 + 1]! << 8) | print[at * 3 + 2]!) % 10_000).padStart(4, "0"),
    )
    .join(" ");
}
