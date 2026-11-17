
void FUN_6f3db4f0(undefined4 param_1)

{
  float *pfVar1;
  int *piVar2;
  int iVar3;
  int *in_ECX;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined1 local_8 [4];
  
  if (in_ECX[0xc] == 0) {
    FUN_6f038ae0();
  }
  FUN_6f65f700(in_ECX);
  pfVar1 = (float *)FUN_6f3f75f0(local_8,in_ECX[0x14]);
  if (*pfVar1 != DAT_6fbb81d4) {
    piVar2 = (int *)in_ECX[0xc];
    if (piVar2 == (int *)0x0) {
      piVar2 = (int *)FUN_6f038ae0();
    }
    param_1 = (**(code **)(*piVar2 + 0xec))();
  }
  FUN_6f1c3330(param_1);
  uVar6 = 0;
  uVar5 = 0;
  uVar4 = 0;
  iVar3 = (**(code **)(*in_ECX + 0x360))(0,0,0);
  FUN_6f23db10(-iVar3,uVar4,uVar5,uVar6);
  uVar6 = 0;
  uVar5 = 0;
  uVar4 = 0;
  iVar3 = (**(code **)(*in_ECX + 0x364))(0,0,0);
  FUN_6f23db50(-iVar3,uVar4,uVar5,uVar6);
  if (in_ECX[0xc] == 0) {
    FUN_6f038ae0();
  }
  FUN_6f5e35e0(0,param_1);
  return;
}

