import { expect, test } from "vitest";
import { follow } from "./follow.ts";

/** Questions that wait until the test answers them. */
function desk() {
  const asked: { name: string; answer: (value: string) => void; refuse: () => void }[] = [];
  const question = (name: string) => () =>
    new Promise<string>((answer, refuse) => asked.push({ name, answer, refuse: () => refuse(new Error(name)) }));
  return { asked, question, names: () => asked.map(({ name }) => name) };
}
const settle = () => new Promise((done) => setTimeout(done));

test("asks one question at a time and ends with the last one", async () => {
  const { asked, question, names } = desk();
  const shown: string[] = [];
  const ask = follow<string>((answer) => shown.push(answer));
  for (const day of ["monday", "tuesday", "wednesday"]) ask("news", question(day));
  expect(names()).toEqual(["monday"]);
  asked[0]!.answer("m");
  await settle();
  expect(names()).toEqual(["monday", "wednesday"]);
  asked[1]!.answer("w");
  await settle();
  expect(shown).toEqual(["m", "w"]);
  ask("news", question("thursday"));
  expect(names()).toHaveLength(3);
});

test("drops the answer about a subject that was left", async () => {
  const { asked, question } = desk();
  const shown: string[] = [];
  const ask = follow<string>((answer) => shown.push(answer));
  ask("Rio", question("Rio"));
  ask("Campos", question("Campos"));
  asked[1]!.answer("Campos");
  await settle();
  asked[0]!.answer("Rio");
  await settle();
  expect(shown).toEqual(["Campos"]);
});

test("goes on after a question that failed", async () => {
  const { asked, question } = desk();
  const heard: string[] = [];
  const ask = follow<string>(
    (answer) => heard.push(answer),
    () => heard.push("failed"),
  );
  ask("news", question("first"));
  ask("news", question("second"));
  asked[0]!.refuse();
  await settle();
  asked[1]!.answer("second");
  await settle();
  expect(heard).toEqual(["failed", "second"]);
});
