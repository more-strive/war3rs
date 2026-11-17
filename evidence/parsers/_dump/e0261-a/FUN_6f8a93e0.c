
void FUN_6f8a93e0(undefined4 param_1,undefined4 param_2,int param_3,float param_4,int param_5)

{
  undefined4 uVar1;
  float *pfVar2;
  int in_ECX;
  undefined4 uVar3;
  undefined4 uVar4;
  
  if (param_3 != 0) {
    (*(code *)**(undefined4 **)(in_ECX + 0xd0))(param_1,1);
    (*(code *)**(undefined4 **)(in_ECX + 0xd8))(param_2,1);
    (*(code *)**(undefined4 **)(in_ECX + 0xe0))(param_4,1);
  }
  FUN_6f8ac510();
  if (param_5 != 0) {
    if ((*(uint *)(in_ECX + 0x6c) & 0x4100) == 0) {
      if ((*(uint *)(in_ECX + 0x6c) & 0x8000) != 0) {
        uVar4 = 0x20;
        goto LAB_6f8a944d;
      }
    }
    else {
      uVar4 = 2;
LAB_6f8a944d:
      FUN_6f8abd70(uVar4);
    }
    (*(code *)**(undefined4 **)(in_ECX + 0x54))(param_1,1);
    (*(code *)**(undefined4 **)(in_ECX + 0x5c))(param_2,1);
    uVar3 = 1;
    uVar4 = param_4;
    uVar1 = FUN_6f8a9b30(&param_4);
    FUN_6f03e790(param_1,param_2,0xd0196,0xd0198,in_ECX,uVar1,uVar3,uVar4);
  }
  param_4 = *(float *)(in_ECX + 0xfc);
  pfVar2 = (float *)FUN_6f0528b0(&param_4);
  param_4 = ABS(*pfVar2);
  if (param_4 < DAT_6fb59398) {
    param_4 = *(float *)(in_ECX + 0x104);
    pfVar2 = (float *)FUN_6f0528b0(&param_4);
    param_4 = ABS(*pfVar2);
    if (param_4 < DAT_6fb59398) goto LAB_6f8a9501;
  }
  *(undefined4 *)(in_ECX + 0x70) = 0xd0014;
LAB_6f8a9501:
  FUN_6f8a65c0();
  return;
}

