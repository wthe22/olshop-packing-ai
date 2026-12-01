// How far a long run of the back end has come: `done` of `all` dates (the `*-progress` events).
export interface Progress {
  done: number;
  all: number;
}
