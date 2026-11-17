
void FUN_6f8abd70(int param_1)

{
  undefined4 uVar1;
  uint uVar2;
  int in_ECX;
  
  FUN_6f03c2c0(param_1 != 2);
  uVar1 = FUN_6f668680();
  FUN_6f03f510(uVar1);
  uVar1 = FUN_6f668700();
  uVar2 = FUN_6f668700(uVar1);
  FUN_6f03f600(uVar2 & 0xfffffff7,uVar1);
  if (param_1 == 2) {
    *(uint *)(in_ECX + 0x6c) = *(uint *)(in_ECX + 0x6c) | 8;
    return;
  }
  *(uint *)(in_ECX + 0x6c) = *(uint *)(in_ECX + 0x6c) & 0xfffffff7;
  return;
}

