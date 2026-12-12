export function inherits(
  ctor: { super_?: unknown; prototype: object },
  superCtor: { prototype: object },
): void {
  if (!ctor || !superCtor) return;
  ctor.super_ = superCtor;
  Object.setPrototypeOf(ctor.prototype, superCtor.prototype);
}

export default { inherits };
