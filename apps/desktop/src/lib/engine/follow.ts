/**
 * Keeps a screen up to date with something that changes as the days pass.
 *
 * Days pass faster than some answers arrive. So there is one question at a time for each subject, an answer about a subject that was left is
 * dropped, and the last question is always answered: the screen moves with the world and ends in the present.
 */
export function follow<T>(show: (answer: T) => void, failed: () => void = () => {}) {
  let line: { subject: string; next: (() => Promise<T>) | null } | null = null;
  return (subject: string, question: () => Promise<T>): void => {
    if (line?.subject === subject) return void (line.next = question);
    const mine: NonNullable<typeof line> = { subject, next: question };
    line = mine;
    void (async () => {
      while (line === mine && mine.next) {
        const next = mine.next;
        mine.next = null;
        try {
          const answer = await next();
          if (line === mine) show(answer);
        } catch {
          if (line === mine) failed();
        }
      }
      if (line === mine) line = null;
    })();
  };
}
