
undefined4 FUN_6f39feb0(int param_1)

{
  uint uVar1;
  undefined4 uVar2;
  
  uVar1 = *(uint *)(param_1 + 8);
  if (uVar1 < 0x40060065) {
    if (uVar1 == 0x40060064) {
      uVar2 = FUN_6f3a1db0(param_1);
      return uVar2;
    }
    switch(uVar1) {
    case 0:
      FUN_6f39d810();
      FUN_6f3b2180(2);
      return 1;
    case 1:
      FUN_6f39db40();
      FUN_6f3b2180(4);
      return 1;
    case 2:
      FUN_6f39df90();
      FUN_6f3b2180(3);
      return 1;
    case 3:
      FUN_6f39da70();
      FUN_6f3b2180(5);
      return 1;
    case 4:
      uVar2 = FUN_6f3a5630();
      return uVar2;
    case 5:
      uVar2 = FUN_6f3a0e00(param_1);
      return uVar2;
    case 6:
      uVar2 = FUN_6f3a75d0(param_1);
      return uVar2;
    case 7:
      uVar2 = FUN_6f3a5bc0(param_1);
      return uVar2;
    case 8:
      uVar2 = FUN_6f3a5020(param_1);
      return uVar2;
    case 9:
      uVar2 = FUN_6f3a5100();
      return uVar2;
    case 10:
      uVar2 = FUN_6f39f220();
      return uVar2;
    }
  }
  return 0;
}

