
void FUN_6f67bc50(undefined4 param_1)

{
  undefined4 uVar1;
  int iVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  
  uVar6 = 1;
  uVar5 = 1;
  uVar4 = 0;
  uVar3 = 1;
  uVar1 = FUN_6f5c6050(1,0,1,1);
  iVar2 = FUN_6f46f440(uVar1,uVar3,uVar4,uVar5,uVar6);
  if (iVar2 != 0) {
    *(undefined4 *)(iVar2 + 0x6c) = param_1;
    thunk_FUN_6f359920();
  }
  return;
}

