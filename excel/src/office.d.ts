declare const Office: {
  onReady(callback: () => void): Promise<unknown>;
};
declare const CustomFunctions: {
  associate(
    id: string,
    fn: (...args: never[]) => number | string | (number | string | Error)[][],
  ): void;
  ErrorCode: {
    readonly invalidNumber: "#NUM!";
    readonly notAvailable: "#N/A";
    readonly invalidValue: "#VALUE!";
  };
  Error: new (code: string, message?: string) => Error;
};
