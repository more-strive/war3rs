
undefined4 FUN_6f3a05a0(int param_1)

{
  uint uVar1;
  
  uVar1 = *(uint *)(param_1 + 8);
  if (uVar1 < 0x1a00cb) {
    if (uVar1 == 0x1a00ca) {
      FUN_6f3a4a40();
      return 1;
    }
    if (uVar1 == 8) {
      FUN_6f3a51c0();
      return 1;
    }
    if (uVar1 == 0x1a00c9) {
      FUN_6f3a5230();
      return 1;
    }
  }
  else if (uVar1 == 0x40060064) {
    FUN_6f3a1e50(param_1);
  }
  return 1;
}

