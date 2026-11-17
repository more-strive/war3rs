
void FUN_6f40d0e0(void)

{
  uint uVar1;
  int iVar2;
  undefined4 *puVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  int *in_ECX;
  uint uVar6;
  uint uVar7;
  undefined4 uVar8;
  
  FUN_6f40cc80();
  if (in_ECX[0xc] == 0) {
    FUN_6f038ae0();
  }
  iVar2 = FUN_6f325fc0();
  uVar7 = *(uint *)(iVar2 + 4);
  iVar2 = FUN_6f3267d0();
  uVar1 = *(uint *)(iVar2 + 4);
  if (uVar7 != 0) {
    uVar6 = 0;
    do {
      iVar2 = FUN_6f6ace60();
      if (iVar2 != 0) {
        puVar3 = (undefined4 *)FUN_6f326b20();
        uVar8 = 0;
        uVar4 = (**(code **)(*in_ECX + 0x32c))(0);
        uVar5 = FUN_6f326ae0(uVar4);
        FUN_6f359a80(*puVar3,puVar3[1],uVar5,uVar4,uVar8);
      }
      uVar6 = uVar6 + 1;
    } while (uVar6 < uVar7);
  }
  uVar7 = 0;
  if (uVar1 != 0) {
    do {
      iVar2 = FUN_6f66ec30();
      if (iVar2 != 0) {
        puVar3 = (undefined4 *)FUN_6f326b20();
        uVar8 = 0;
        uVar4 = (**(code **)(*in_ECX + 0x330))(0);
        uVar5 = FUN_6f326ae0(uVar4);
        FUN_6f359a80(*puVar3,puVar3[1],uVar5,uVar4,uVar8);
      }
      uVar7 = uVar7 + 1;
    } while (uVar7 < uVar1);
  }
  iVar2 = thunk_FUN_6f31f800();
  if (iVar2 != 0) {
    uVar7 = 0xd003b;
    do {
      FUN_6f359a80(uVar7 + 1 & 3,uVar7 - 0xd003b >> 2,0,0x100200,0);
      uVar7 = uVar7 + 1;
    } while (uVar7 < 0xd0047);
  }
  return;
}

