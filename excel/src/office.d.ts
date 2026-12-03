declare namespace Office {
  function onReady(callback: () => void): Promise<unknown>;
}
declare namespace CustomFunctions {
  function associate(id: string, fn: (...args: never[]) => number): void;
  const ErrorCode: {
    readonly invalidNumber: "#NUM!";
    readonly notAvailable: "#N/A";
    readonly invalidValue: "#VALUE!";
  };
  class Error extends globalThis.Error {
    constructor(code: string, message?: string);
  }
}
