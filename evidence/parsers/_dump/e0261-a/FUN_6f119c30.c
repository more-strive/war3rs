
void FUN_6f119c30(int param_1)

{
  uint uVar1;
  undefined4 uVar2;
  
  uVar2 = 0;
  if ((*(uint *)(param_1 + 0x28) & 0x20000) != 0) {
    uVar1 = *(uint *)(*(int *)(*(int *)(param_1 + 0x14) + 0xa8) + 0x88);
    if (((uVar1 & 0x10000000) == 0) || ((uVar1 & 0x20000000) != 0)) {
      uVar2 = 0;
    }
    else {
      uVar2 = 1;
    }
  }
  FUN_6f11a4c0(0);
  FUN_6f11da90(1,1,*(uint *)(param_1 + 0x28) >> 0x11 & 1,uVar2,0,0,0);
  return;
}

